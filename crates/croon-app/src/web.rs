//! Las dos vistas web: la interfaz local y la página oficial.

use crate::{system, Event};
use croon_core::{
    lang::{self, Language},
    navigation::{self, Destination, MUSIC_ORIGIN},
    theme::{self, Theme},
};
use std::{
    borrow::Cow,
    cell::{Cell, RefCell},
    path::PathBuf,
    rc::Rc,
    sync::{Arc, Mutex, PoisonError},
};
use tao::{
    event_loop::EventLoopProxy,
    window::{Window, WindowId},
};
use webview2_com::{
    take_pwstr, AddScriptToExecuteOnDocumentCreatedCompletedHandler, ContentLoadingEventHandler,
    ContextMenuRequestedEventHandler, FocusChangedEventHandler, Microsoft::Web::WebView2::Win32::*,
    NavigationCompletedEventHandler, ProcessFailedEventHandler, WindowCloseRequestedEventHandler,
};
use windows::core::{Interface, BOOL, HSTRING, PWSTR};
use wry::{
    http::{header, Request, Response},
    NewWindowResponse, PageLoadEvent, Rect, WebContext, WebView, WebViewBuilder,
    WebViewBuilderExtWindows, WebViewExtWindows,
};

mod files {
    include!(concat!(env!("OUT_DIR"), "/web.rs"));
}

const UI_ORIGIN: &str = "https://croon.localhost";

/// Los argumentos por defecto de wry sin msSmartScreenProtection en la lista de funciones
/// desactivadas: aquí se inicia sesión en Google y SmartScreen debe seguir activo.
/// HardwareMediaKeyHandling pondría los controles multimedia de Windows a nombre de WebView2;
/// de ellos se ocupa media.rs, a nombre de Croon.
/// AudioServiceOutOfProcess sacaría el sonido de un proceso nieto de Croon. Windows solo busca
/// en los hijos directos cuando se le pide el sonido de un programa, y OBS grabaría silencio.
/// Las dos vistas comparten entorno, así que comparten también estos argumentos.
/// Con la página oculta, el motor frena sus temporizadores a uno por segundo, y al cambiar de canción
/// la página espera varios: disable-background-timer-throttling lo quita. Oculta sigue sin dibujarse.
const BROWSER_ARGS: &str =
    "--disable-features=msWebOOUI,msPdfOOUI,HardwareMediaKeyHandling,AudioServiceOutOfProcess --autoplay-policy=no-user-gesture-required --disable-background-timer-throttling";

const POLICY: &str = "default-src 'none'; script-src 'self'; style-src 'self' 'unsafe-inline'; \
    font-src 'self'; img-src 'self' data: https://*.googleusercontent.com https://*.ytimg.com \
    https://*.ggpht.com; base-uri 'none'; form-action 'none'; frame-ancestors 'none'";

pub struct Views {
    pub ui: WebView,
    pub page: WebView,
    pub sign_in: Rc<SignIn>,
    /// El de ahora: la interfaz lo pide si se carga de nuevo.
    theme: Arc<Mutex<&'static Theme>>,
    /// El guion que da a la página el tema elegido con Croon abierto, desde su primer dibujo.
    colors: Rc<RefCell<Option<HSTRING>>>,
}

/// Cómo nacen las vistas.
pub struct Look {
    /// La página, con el aspecto de Croon.
    pub dressed: bool,
    /// Preferir la canción al vídeo.
    pub songs: bool,
    pub theme: &'static Theme,
}

/// La ventana para los inicios de sesión que piden una aparte. Tiene los mismos filtros que la
/// página, y su título dice siempre en qué sitio está.
pub struct SignIn {
    window: Rc<Window>,
    view: RefCell<Option<WebView>>,
}

impl SignIn {
    pub fn new(window: Window) -> Self {
        Self {
            window: Rc::new(window),
            view: RefCell::new(None),
        }
    }

    pub fn id(&self) -> WindowId {
        self.window.id()
    }

    pub fn close(&self) {
        self.window.set_visible(false);
        self.view.take();
    }

    fn open(
        &self,
        environment: ICoreWebView2Environment,
        proxy: &EventLoopProxy<Event>,
    ) -> wry::Result<ICoreWebView2> {
        self.close();
        let (moves, links, title) = (proxy.clone(), proxy.clone(), self.window.clone());
        title.set_title("Croon");
        let view = WebViewBuilder::new()
            .with_environment(environment)
            .with_devtools(cfg!(debug_assertions))
            .with_navigation_handler(move |url| route(navigation::page(&url), url, &moves))
            .with_new_window_req_handler(move |url, _| {
                if navigation::popup(&url) != Destination::Blocked {
                    let _ = links.send_event(Event::OpenInBrowser(url));
                }
                NewWindowResponse::Deny
            })
            .with_on_page_load_handler(move |_, url| {
                title.set_title(&format!("{} - Croon", navigation::for_log(&url)));
            })
            .build(&*self.window)?;
        let webview = view.webview();
        let closed = proxy.clone();
        let mut token = 0;
        unsafe {
            webview.add_WindowCloseRequested(
                &WindowCloseRequestedEventHandler::create(Box::new(move |_, _| {
                    let _ = closed.send_event(Event::SignInClosed);
                    Ok(())
                })),
                &mut token,
            )?;
        }
        self.view.replace(Some(view));
        self.window.set_visible(true);
        self.window.set_focus();
        Ok(webview)
    }
}

/// Avisa si la vista deja de funcionar y, en la página, de cómo acaba cada carga.
fn watch(view: &WebView, page: bool, proxy: &EventLoopProxy<Event>) -> wry::Result<()> {
    let webview = view.webview();
    let (failures, loads) = (proxy.clone(), proxy.clone());
    let mut token = 0;
    unsafe {
        webview.add_ProcessFailed(
            &ProcessFailedEventHandler::create(Box::new(move |_, args| {
                let mut kind = COREWEBVIEW2_PROCESS_FAILED_KIND::default();
                if let Some(args) = args {
                    args.ProcessFailedKind(&mut kind)?;
                }
                let event = match kind {
                    COREWEBVIEW2_PROCESS_FAILED_KIND_BROWSER_PROCESS_EXITED => Event::BrowserFailed,
                    COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED => {
                        Event::ViewFailed { page }
                    }
                    // Los demás se recuperan solos; recargar podría cortar lo que suena.
                    _ => {
                        system::log(&format!("WebView2 perdió un proceso auxiliar ({})", kind.0));
                        return Ok(());
                    }
                };
                let _ = failures.send_event(event);
                Ok(())
            })),
            &mut token,
        )?;
        if page {
            // La última carga que llegó a sustituir a la página, aunque fuera por un error.
            let shown = Rc::new(Cell::new(0));
            let last_shown = shown.clone();
            webview.add_ContentLoading(
                &ContentLoadingEventHandler::create(Box::new(move |_, args| {
                    let Some(args) = args else { return Ok(()) };
                    let mut id = 0;
                    args.NavigationId(&mut id)?;
                    last_shown.set(id);
                    Ok(())
                })),
                &mut token,
            )?;
            webview.add_NavigationCompleted(
                &NavigationCompletedEventHandler::create(Box::new(move |_, args| {
                    let Some(args) = args else { return Ok(()) };
                    let mut ok = BOOL(0);
                    let mut status = COREWEBVIEW2_WEB_ERROR_STATUS::default();
                    args.IsSuccess(&mut ok)?;
                    args.WebErrorStatus(&mut status)?;
                    let mut id = 0;
                    args.NavigationId(&mut id)?;
                    // Una navegación cancelada (por el filtro, por otra nueva) no cambia nada, y
                    // una interrumpida antes de mostrarse deja la página de antes, que funciona.
                    if !ok.as_bool()
                        && status != COREWEBVIEW2_WEB_ERROR_STATUS_OPERATION_CANCELED
                        && id == shown.get()
                    {
                        let _ = loads.send_event(Event::PageFailed);
                    }
                    Ok(())
                })),
                &mut token,
            )?;
        }
    }
    Ok(())
}

/// Avisa de cuál de las dos vistas tiene el teclado.
fn watch_keyboard(view: &WebView, page: bool, proxy: &EventLoopProxy<Event>) -> wry::Result<()> {
    let proxy = proxy.clone();
    let mut token = 0;
    unsafe {
        view.controller().add_GotFocus(
            &FocusChangedEventHandler::create(Box::new(move |_, _| {
                let _ = proxy.send_event(Event::ViewFocused { page });
                Ok(())
            })),
            &mut token,
        )?;
    }
    Ok(())
}

/// Lo único que ofrece el clic derecho en la página: editar texto. Actualizar, por ejemplo,
/// cortaría la música o un anuncio.
fn stays_in_menu(name: &str) -> bool {
    [
        "undo",
        "redo",
        "cut",
        "copy",
        "paste",
        "pasteAndMatchStyle",
        "selectAll",
    ]
    .contains(&name)
}

fn trim_menu(view: &WebView) -> windows::core::Result<()> {
    let mut token = 0;
    unsafe {
        view.webview()
            .cast::<ICoreWebView2_11>()?
            .add_ContextMenuRequested(
                &ContextMenuRequestedEventHandler::create(Box::new(|_, args| {
                    let Some(args) = args else { return Ok(()) };
                    let items = args.MenuItems()?;
                    let mut count = 0;
                    items.Count(&mut count)?;
                    let mut useful = false;
                    for i in (0..count).rev() {
                        let item = items.GetValueAtIndex(i)?;
                        let mut name = PWSTR::null();
                        item.Name(&mut name)?;
                        if stays_in_menu(&take_pwstr(name)) {
                            let mut enabled = BOOL(0);
                            item.IsEnabled(&mut enabled)?;
                            useful |= enabled.as_bool();
                        } else {
                            items.RemoveValueAtIndex(i)?;
                        }
                    }
                    // Sin nada que ofrecer no se abre ningún menú.
                    if !useful {
                        args.SetHandled(true)?;
                    }
                    Ok(())
                })),
                &mut token,
            )
    }
}

/// Los colores del tema para la interfaz. No es un archivo: cambia con el ajuste.
const THEME_SHEET: &str = "/tema.css";
const ENGLISH_PAGE: &str = "<html lang=\"en\">";
const SPANISH_PAGE: &str = "<html lang=\"es-419\">";

fn serve(request: &Request<Vec<u8>>, theme: &Theme) -> Response<Cow<'static, [u8]>> {
    let path = match request.uri().path() {
        "/" | "" => "/index.html",
        path => path,
    };
    let body = if path == THEME_SHEET {
        Some(Cow::Owned(theme.ui_css().into_bytes()))
    } else {
        let file = files::FILES.iter().find(|(name, _)| *name == path);
        file.map(|(_, bytes)| Cow::Borrowed(*bytes))
    };
    // La interfaz nace ya en su idioma.
    let body = match body {
        Some(page) if path == "/index.html" && lang::current() == Language::Spanish => {
            let page = String::from_utf8_lossy(&page).replacen(ENGLISH_PAGE, SPANISH_PAGE, 1);
            Some(Cow::Owned(page.into_bytes()))
        }
        other => other,
    };
    let kind = match path.rsplit('.').next().unwrap_or("") {
        "html" => "text/html; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "js" => "text/javascript; charset=utf-8",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "woff2" => "font/woff2",
        "ttf" => "font/ttf",
        _ => "text/plain; charset=utf-8",
    };
    Response::builder()
        .status(if body.is_some() { 200 } else { 404 })
        .header(header::CONTENT_TYPE, kind)
        .header("Content-Security-Policy", POLICY)
        .header("X-Content-Type-Options", "nosniff")
        .header(header::CACHE_CONTROL, "no-store")
        .body(body.unwrap_or_default())
        .unwrap_or_default()
}

/// WebView2 ejecuta el guion en todas las páginas y marcos: solo debe actuar en la oficial.
fn bridge_script() -> String {
    format!(
        "if (window.top === window && location.origin === '{MUSIC_ORIGIN}') {{ (function () {{\n{}\n}})(); }}",
        files::BRIDGE
    )
}

/// Lo que corre antes que la página. Con `dressed` ya nace con el aspecto de Croon.
fn start_script(look: &Look) -> String {
    let mut script = bridge_script();
    if look.dressed {
        script.push('\n');
        script.push_str(&colors_script(true, look.theme));
        script.push_str(&dress_script(true));
    }
    if look.songs {
        script.push('\n');
        script.push_str(&songs_script(true));
    }
    script
}

/// La orden que pone o quita el aspecto de Croon en la página oficial.
pub fn dress_script(on: bool) -> String {
    let order = if on {
        serde_json::json!({"cmd": "dress", "on": true, "css": files::DRESS, "font": files::FONT_BASE64})
    } else {
        serde_json::json!({"cmd": "dress", "on": false})
    };
    format!("window.__croon && window.__croon.cmd({order});")
}

/// Los colores de la página con un tema: la hoja común y, detrás, las variables del tema.
fn colors_css(theme: &Theme) -> String {
    format!("{}\n{}", files::COLORS, theme.page_css())
}

/// Lo que se ve de una vista hasta que pinta su contenido.
fn background(theme: &Theme) -> (u8, u8, u8, u8) {
    let (r, g, b) = theme::rgb(theme.colors.fondo);
    (r, g, b, 255)
}

/// La orden que pone o quita los colores de Croon. No ocultan nada: siguen durante un anuncio.
pub fn colors_script(on: bool, theme: &Theme) -> String {
    let order = if on {
        serde_json::json!({"cmd": "colors", "on": true, "css": colors_css(theme)})
    } else {
        serde_json::json!({"cmd": "colors", "on": false})
    };
    format!("window.__croon && window.__croon.cmd({order});")
}

/// La orden que prefiere la canción al vídeo.
pub fn songs_script(on: bool) -> String {
    let order = serde_json::json!({"cmd": "songs", "on": on});
    format!("window.__croon && window.__croon.cmd({order});")
}

fn is_ui(url: &str) -> bool {
    url.strip_prefix(UI_ORIGIN)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}

/// Lleva fuera de Croon lo que no le corresponde. Devuelve true si se queda dentro.
fn route(destination: Destination, url: String, proxy: &EventLoopProxy<Event>) -> bool {
    match destination {
        Destination::Inside => return true,
        Destination::Browser => {
            let _ = proxy.send_event(Event::OpenInBrowser(url));
        }
        Destination::Blocked => system::log("dirección bloqueada"),
    }
    false
}

impl Views {
    pub fn new(
        window: &Window,
        profile: PathBuf,
        bounds: Rect,
        sign_in: SignIn,
        look: Look,
        proxy: &EventLoopProxy<Event>,
    ) -> wry::Result<Self> {
        let mut context = WebContext::new(Some(profile));
        let size = window.inner_size();
        let full = Rect {
            position: tao::dpi::PhysicalPosition::new(0, 0).into(),
            size: size.into(),
        };

        let theme = Arc::new(Mutex::new(look.theme));
        let served = theme.clone();
        let (messages, links) = (proxy.clone(), proxy.clone());
        let ui = WebViewBuilder::new_with_web_context(&mut context)
            .with_additional_browser_args(BROWSER_ARGS)
            .with_https_scheme(true)
            .with_custom_protocol("croon".into(), move |_, request| {
                serve(
                    &request,
                    *served.lock().unwrap_or_else(PoisonError::into_inner),
                )
            })
            .with_url("croon://localhost/")
            .with_bounds(full)
            .with_background_color(background(look.theme))
            .with_devtools(cfg!(debug_assertions))
            .with_browser_accelerator_keys(cfg!(debug_assertions))
            .with_default_context_menus(cfg!(debug_assertions))
            .with_ipc_handler(move |request| {
                if is_ui(&request.uri().to_string()) {
                    let _ = messages.send_event(Event::FromUi(request.into_body()));
                }
            })
            .with_navigation_handler(|url| is_ui(&url))
            .with_new_window_req_handler(move |url, _| {
                if navigation::popup(&url) != Destination::Blocked {
                    let _ = links.send_event(Event::OpenInBrowser(url));
                }
                NewWindowResponse::Deny
            })
            .build_as_child(window)?;

        let (messages, links, popups, loads) =
            (proxy.clone(), proxy.clone(), proxy.clone(), proxy.clone());
        let sign_in = Rc::new(sign_in);
        let dialog = sign_in.clone();
        let page = WebViewBuilder::new()
            .with_environment(ui.environment())
            .with_url(MUSIC_ORIGIN)
            .with_bounds(bounds)
            .with_background_color(background(look.theme))
            .with_devtools(cfg!(debug_assertions))
            .with_browser_accelerator_keys(cfg!(debug_assertions)) // F5 cortaría un anuncio
            .with_initialization_script(start_script(&look))
            .with_ipc_handler(move |request| {
                if navigation::is_music(&request.uri().to_string()) {
                    let _ = messages.send_event(Event::FromPage(request.into_body()));
                }
            })
            .with_navigation_handler(move |url| {
                let destination = navigation::page(&url);
                if destination == Destination::Browser && navigation::is_youtube(&url) {
                    let _ = links.send_event(Event::YoutubeAsked(url));
                    return false;
                }
                if destination == Destination::Inside {
                    let _ = links.send_event(Event::PageMoving(url.clone()));
                }
                route(destination, url, &links)
            })
            .with_new_window_req_handler(move |url, features| {
                // Las de inicio de sesión necesitan conservar la relación con la página.
                if !route(navigation::popup(&url), url, &popups) {
                    return NewWindowResponse::Deny;
                }
                match dialog.open(features.opener.environment, &popups) {
                    Ok(webview) => NewWindowResponse::Create { webview },
                    Err(_) => {
                        system::log("no se pudo abrir la ventana de inicio de sesión");
                        NewWindowResponse::Deny
                    }
                }
            })
            .with_on_page_load_handler(move |event, url| {
                if matches!(event, PageLoadEvent::Started) {
                    let _ = loads.send_event(Event::PageStarted(url));
                }
            })
            .build_as_child(window)?;

        system::clip_siblings(ui.hwnd());
        system::clip_siblings(page.hwnd());
        watch(&ui, false, proxy)?;
        watch(&page, true, proxy)?;
        watch_keyboard(&ui, false, proxy)?;
        watch_keyboard(&page, true, proxy)?;
        if trim_menu(&page).is_err() {
            // Un WebView2 antiguo no deja elegir: mejor sin menú que con Actualizar.
            system::log("la página se queda sin menú del clic derecho");
            let settings = unsafe { page.webview().Settings()? };
            unsafe { settings.SetAreDefaultContextMenusEnabled(false)? };
        }
        Ok(Self {
            ui,
            page,
            sign_in,
            theme,
            colors: Rc::default(),
        })
    }

    /// Pone un tema en marcha sin recargar nada. Los colores de lo que ya se ve los cambian la
    /// interfaz y el puente; aquí va lo que hay alrededor y lo que se cargue después.
    pub fn paint(&self, window: &Window, dressed: bool, theme: &'static Theme) {
        *self.theme.lock().unwrap_or_else(PoisonError::into_inner) = theme;
        system::paint_window(window, theme);
        system::paint_window(&self.sign_in.window, theme);
        for view in [&self.ui, &self.page] {
            let _ = view.set_background_color(background(theme));
        }
        // Va detrás del guion del arranque, que lleva el tema de entonces.
        let (webview, last) = (self.page.webview(), self.colors.clone());
        let script = HSTRING::from(colors_script(dressed, theme));
        let page = webview.clone();
        let done = AddScriptToExecuteOnDocumentCreatedCompletedHandler::create(Box::new(
            move |added, id| {
                added?;
                if let Some(old) = last.replace(Some(HSTRING::from(id))) {
                    unsafe { page.RemoveScriptToExecuteOnDocumentCreated(&old)? };
                }
                Ok(())
            },
        ));
        if unsafe { webview.AddScriptToExecuteOnDocumentCreated(&script, &done) }.is_err() {
            system::log("el tema no quedó puesto para la próxima carga");
        }
    }

    /// Si en la página suena algo, aunque esté silenciado. En la duda, sí.
    pub fn audible(&self) -> bool {
        let mut playing = BOOL(1);
        let read = self
            .page
            .webview()
            .cast::<ICoreWebView2_8>()
            .and_then(|view| unsafe { view.IsDocumentPlayingAudio(&mut playing) });
        read.is_err() || playing.as_bool()
    }

    /// Píxeles físicos por píxel CSS en la interfaz: pantalla y tamaño de texto de Windows.
    pub fn scale(&self, window: &Window) -> f64 {
        let mut scale = 0.0;
        let read = self
            .ui
            .controller()
            .cast::<ICoreWebView2Controller3>()
            .and_then(|c| unsafe { c.RasterizationScale(&mut scale) });
        if read.is_ok() && scale > 0.0 {
            scale
        } else {
            window.scale_factor()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serves_embedded_files_only() {
        let get = |path: &str| {
            serve(
                &Request::builder()
                    .uri(format!("croon://localhost{path}"))
                    .body(vec![])
                    .unwrap(),
                theme::find("nube"),
            )
        };
        assert_eq!(get("/").status(), 200);
        assert_eq!(
            get("/index.html").headers()[header::CONTENT_TYPE],
            "text/html; charset=utf-8"
        );
        let page = String::from_utf8(get("/").body().to_vec()).unwrap();
        assert_eq!(page.matches(ENGLISH_PAGE).count(), 1);
        assert_eq!(get("/../Cargo.toml").status(), 404);
        let sheet = get("/tema.css");
        assert_eq!(
            sheet.headers()[header::CONTENT_TYPE],
            "text/css; charset=utf-8"
        );
        assert_eq!(sheet.headers()[header::CACHE_CONTROL], "no-store");
        assert_eq!(
            sheet.body().as_ref(),
            theme::find("nube").ui_css().as_bytes()
        );
    }

    #[test]
    fn only_the_local_origin_is_the_ui() {
        assert!(is_ui("https://croon.localhost/") && is_ui("https://croon.localhost/index.html"));
        assert!(!is_ui("https://croon.localhost.evil.com/") && !is_ui("http://croon.localhost/"));
    }

    #[test]
    fn the_page_menu_only_edits_text() {
        assert!(stays_in_menu("copy") && stays_in_menu("paste"));
        for name in [
            "reload",
            "back",
            "forward",
            "saveAs",
            "print",
            "inspectElement",
            "",
            "other",
        ] {
            assert!(!stays_in_menu(name), "{name}");
        }
    }

    /// Estos colores siguen puestos durante un anuncio: no pueden tapar, mover ni esconder nada.
    #[test]
    fn colors_never_hide_anything() {
        assert!(files::COLORS.contains("--c-fondo"));
        let sheets = theme::THEMES.iter().map(|t| (t.id, colors_css(t)));
        for (id, css) in sheets {
            assert!(css.contains(files::COLORS), "{id}");
            for word in FORBIDDEN {
                assert!(!css.contains(word), "{id}: {word}");
            }
        }
    }

    const FORBIDDEN: [&str; 16] = [
        "opacity",
        "display:",
        "display :",
        "visibility",
        "pointer-events",
        "position",
        "transform",
        "height",
        "z-index",
        "clip",
        "filter",
        "content:",
        "url(",
        "margin",
        "inset",
        "overflow",
    ];

    /// Los botones de un anuncio están dentro del reproductor y se quedan como YouTube los pinta.
    #[test]
    fn buttons_inside_the_player_keep_their_colors() {
        let rules = files::COLORS
            .lines()
            .filter(|line| line.starts_with(":is(.ytSpecButton"));
        assert_eq!(rules.clone().count(), 4);
        for rule in rules {
            assert!(rule.contains(":not(ytmusic-player *) {"), "{rule}");
        }
    }

    /// colores.css trae el tema de siempre como respaldo: no puede quedarse atrás.
    #[test]
    fn the_fallback_colors_are_the_usual_theme() {
        let usual = theme::find(theme::DEFAULT);
        for (name, value) in usual.colors.entries() {
            let used = files::COLORS.contains(&format!("var(--c-{name})"));
            assert!(
                !used || files::COLORS.contains(&format!("--c-{name}: {value};")),
                "{name}"
            );
        }
    }

    /// Lo mismo con app.css, y tema.css va detrás para mandar sobre él.
    #[test]
    fn the_ui_falls_back_to_the_usual_theme() {
        let read = |path: &str| {
            let (_, bytes) = files::FILES.iter().find(|(name, _)| *name == path).unwrap();
            std::str::from_utf8(bytes).unwrap()
        };
        for (name, value) in theme::find(theme::DEFAULT).colors.entries() {
            assert!(
                read("/app.css").contains(&format!("--{name}:{value}")),
                "{name}"
            );
        }
        let html = read("/index.html");
        assert!(html.find("href=\"app.css\"") < html.find("href=\"tema.css\""));
    }

    #[test]
    fn the_page_is_born_with_the_chosen_theme() {
        let look = |dressed| Look {
            dressed,
            songs: false,
            theme: theme::find("vino"),
        };
        let fondo = theme::find("vino").colors.fondo;
        assert!(start_script(&look(true)).contains(fondo));
        assert!(!start_script(&look(false)).contains(fondo));
        assert!(!colors_script(false, theme::find("vino")).contains(fondo));
    }

    #[test]
    fn smart_screen_stays_on() {
        assert!(!BROWSER_ARGS.contains("msSmartScreenProtection"));
    }

    #[test]
    fn sound_and_media_controls_belong_to_croon() {
        for feature in ["HardwareMediaKeyHandling", "AudioServiceOutOfProcess"] {
            assert!(BROWSER_ARGS.contains(feature), "{feature}");
        }
        assert_eq!(BROWSER_ARGS.matches("--disable-features").count(), 1);
    }
}

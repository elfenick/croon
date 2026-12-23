#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod hotkeys;
mod identity;
mod lrclib;
mod media;
mod system;
mod taskbar;
mod tray;
mod update;
mod web;

use app::{App, FIRST_LAYOUT, MIN_WINDOW};
use croon_core::{
    history,
    lang::{self, say},
    layout::{fit_window, Area},
    lyrics::Lyrics,
    messages::Command,
    navigation,
    settings::{self, WindowPlace},
    theme,
    update::{Failure, Update},
};
use global_hotkey::{GlobalHotKeyEvent, HotKeyState};
use rusqlite::{Connection, ErrorCode};
use std::{
    fs,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};
use tao::{
    dpi::{LogicalPosition, LogicalSize, PhysicalPosition, PhysicalSize},
    event::{Event as LoopEvent, StartCause, WindowEvent},
    event_loop::{ControlFlow, EventLoop, EventLoopBuilder},
    platform::windows::{IconExtWindows, WindowBuilderExtWindows, WindowExtWindows},
    window::{Icon, Theme, Window, WindowBuilder},
};
use windows::Win32::Foundation::HWND;
use wry::Rect;

#[derive(Debug)]
pub enum Event {
    FromPage(String),
    FromUi(String),
    PageStarted(String),
    /// La página oficial va de camino a otra dirección.
    PageMoving(String),
    /// La página oficial quería ir a YouTube, que no es YouTube Music.
    YoutubeAsked(String),
    OpenInBrowser(String),
    /// La página oficial no llegó a cargarse.
    PageFailed,
    /// Se cerró el proceso que dibuja la página oficial o la interfaz.
    ViewFailed {
        page: bool,
    },
    /// El teclado ha pasado a la página oficial o a la interfaz.
    ViewFocused {
        page: bool,
    },
    /// Se cerró WebView2 entero.
    BrowserFailed,
    SignInClosed,
    Hotkey(u32),
    /// Orden de los controles multimedia de Windows.
    Media(Command),
    /// La barra de tareas ya tiene el botón de Croon, o lo ha creado de nuevo.
    TaskbarReady,
    /// Lo que se pide desde el icono junto al reloj.
    Tray(tray::Ask),
    /// El Explorador se reinició y se llevó ese icono.
    TrayLost,
    /// Puede haber cambiado entre claro y oscuro.
    TaskbarColors,
    /// Toca otro cuadro de la animación de la ventana.
    Frame,
    Lyrics {
        key: String,
        video_id: String,
        lyrics: Lyrics,
    },
    /// Cómo va lo de las versiones nuevas.
    Update(Update),
    /// El instalador está descargado y comprobado: toca cerrarse y dejarle paso.
    UpdateReady {
        version: String,
        path: PathBuf,
    },
}

const NO_WEBVIEW: &str =
    "Croon needs Microsoft Edge WebView2 and can't find it on this computer.\n\n\
    Install it from Microsoft's official page and open Croon again:\n\
    https://developer.microsoft.com/microsoft-edge/webview2/";

fn main() {
    let started = Instant::now();
    // Lo usa el instalador justo después de crear el acceso directo.
    let mut arguments = std::env::args().skip(1);
    if arguments.next().as_deref() == Some("--acceso") {
        let done = arguments.next().map(|path| identity::stamp_shortcut(&path));
        std::process::exit(i32::from(!matches!(done, Some(Ok(())))));
    }
    identity::claim();
    if !system::claim_single_instance() {
        return;
    }
    if system::old_version_open() {
        system::error_box(say(
            "Cauce, the previous version of Croon, is still open.\n\nClose it and open Croon again.",
            "Cauce, la versión anterior de Croon, sigue abierta.\n\nCiérrala y vuelve a abrir Croon.",
        ));
        return;
    }
    let Some(dir) = system::data_dir() else {
        system::error_box("Croon can't create its data folder in %LOCALAPPDATA%.");
        return;
    };
    system::start_log(&dir);
    match wry::webview_version() {
        Ok(version) => system::log(&format!(
            "Croon {} con WebView2 {version}",
            env!("CARGO_PKG_VERSION")
        )),
        Err(_) => {
            system::log("falta WebView2");
            system::error_box(NO_WEBVIEW);
            return;
        }
    }

    let settings_path = dir.join("ajustes.json");
    let (stored, damaged) = settings::load(&settings_path);
    lang::set(stored.settings.language());
    if damaged {
        system::log("ajustes dañados: se guardaron como ajustes.json.bak");
    }
    let database = system::database_path(&dir);
    let db = open_database(&database);

    let event_loop: EventLoop<Event> = EventLoopBuilder::with_user_event().build();
    let proxy = event_loop.create_proxy();
    let theme = stored.settings.theme();
    let window = match create_window(&event_loop, stored.window, theme) {
        Ok(window) => window,
        Err(_) => {
            system::error_box(say(
                "Croon couldn't create its window.",
                "Croon no pudo crear su ventana.",
            ));
            return;
        }
    };
    system::guard_event_window(HWND(window.hwnd() as _));
    system::paint_window(&window, theme);
    // Antes que nada más: el aviso de que el botón ya existe llega una sola vez.
    let taskbar = taskbar::Taskbar::new(HWND(window.hwnd() as _), &proxy);
    let tray = tray::Tray::new(HWND(window.hwnd() as _), &proxy);
    let sign_in = match create_sign_in_window(&event_loop, &window) {
        Ok(window) => {
            system::paint_window(&window, theme);
            web::SignIn::new(window)
        }
        Err(_) => {
            system::error_box(say(
                "Croon couldn't create its window.",
                "Croon no pudo crear su ventana.",
            ));
            return;
        }
    };
    let first = Rect {
        position: LogicalPosition::new(FIRST_LAYOUT.x, FIRST_LAYOUT.y).into(),
        size: LogicalSize::new(FIRST_LAYOUT.w, FIRST_LAYOUT.h).into(),
    };
    let look = web::Look {
        dressed: stored.settings.dress,
        songs: stored.settings.songs && stored.premium_seen,
        theme,
    };
    let views = match web::Views::new(&window, dir.join("web"), first, sign_in, look, &proxy) {
        Ok(views) => views,
        Err(_) => {
            system::log("no se pudo iniciar WebView2");
            system::error_box(say(
                "Croon couldn't start WebView2.\n\nRestart your computer or repair \
                     \"Microsoft Edge WebView2 Runtime\" in Settings > Apps.",
                "Croon no pudo iniciar WebView2.\n\nReinicia la computadora o repara \
                     «Microsoft Edge WebView2 Runtime» en Configuración > Aplicaciones.",
            ));
            return;
        }
    };
    let media = media::Media::new(HWND(window.hwnd() as _), &proxy).ok();
    if media.is_none() {
        system::log("sin controles multimedia de Windows");
    }
    let lookups = lrclib::start(database, proxy.clone());
    let updates = update::start(&dir, stored.settings.updates, proxy.clone());
    let frames = proxy.clone();
    GlobalHotKeyEvent::set_event_handler(Some(move |event: GlobalHotKeyEvent| {
        if event.state() == HotKeyState::Pressed {
            let _ = proxy.send_event(Event::Hotkey(event.id()));
        }
    }));

    let mut app = Some(App::new(
        window,
        views,
        db,
        settings_path,
        stored,
        lookups,
        updates,
        media,
        taskbar,
        tray,
        frames,
        started,
    ));
    event_loop.run(move |event, _, flow| {
        let Some(running) = app.as_mut() else {
            *flow = ControlFlow::Exit;
            return;
        };
        match event {
            LoopEvent::NewEvents(StartCause::ResumeTimeReached { .. }) => {
                running.tick();
            }
            LoopEvent::UserEvent(Event::PageStarted(url)) => {
                system::log(&format!("página: {}", navigation::for_log(&url)));
                running.handle(Event::PageStarted(url));
            }
            LoopEvent::UserEvent(Event::BrowserFailed) => {
                system::log("WebView2 se cerró por un fallo");
                running.save_settings();
                system::error_box(say(
                    "WebView2 stopped working and Croon is going to close.\n\nOpen it again.",
                    "WebView2 dejó de funcionar y Croon se va a cerrar.\n\nVuelve a abrirlo.",
                ));
                system::exit_soon();
                app = None;
                *flow = ControlFlow::Exit;
                return;
            }
            LoopEvent::UserEvent(Event::UpdateReady { version, path }) => {
                if !update::run_installer(&path) {
                    system::log("no se pudo abrir el instalador");
                    running.handle(Event::Update(Update::Failed {
                        version: Some(version),
                        reason: Failure::Installer,
                    }));
                } else {
                    running.handle(Event::Update(Update::Closing { version }));
                    running.leave();
                    app = None;
                    *flow = ControlFlow::Exit;
                    return;
                }
            }
            LoopEvent::UserEvent(Event::Tray(tray::Ask::Quit)) => {
                running.leave();
                app = None;
                *flow = ControlFlow::Exit;
                return;
            }
            LoopEvent::UserEvent(event) => running.handle(event),
            LoopEvent::WindowEvent {
                event: WindowEvent::CloseRequested,
                window_id,
                ..
            } if window_id == running.sign_in_window() => running.handle(Event::SignInClosed),
            LoopEvent::WindowEvent {
                event, window_id, ..
            } if window_id == running.window.id() => {
                match event {
                    WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. } => {
                        running.resized();
                    }
                    WindowEvent::Focused(true) => running.take_keyboard(),
                    WindowEvent::CloseRequested if running.hide_in_tray() => {}
                    WindowEvent::CloseRequested => {
                        running.leave();
                        // Cerrar las vistas antes de salir deja el perfil bien guardado.
                        app = None;
                        *flow = ControlFlow::Exit;
                        return;
                    }
                    _ => {}
                }
            }
            _ => {}
        }
        *flow = running
            .next_deadline()
            .map_or(ControlFlow::Wait, ControlFlow::WaitUntil);
    });
}

/// Oculta hasta que un inicio de sesión pida su propia ventana.
fn create_sign_in_window(
    event_loop: &EventLoop<Event>,
    main: &Window,
) -> Result<Window, tao::error::OsError> {
    WindowBuilder::new()
        .with_title("Croon")
        .with_visible(false)
        .with_owner_window(main.hwnd())
        .with_theme(Some(Theme::Dark))
        .with_inner_size(LogicalSize::new(520.0, 680.0))
        .build(event_loop)
}

fn create_window(
    event_loop: &EventLoop<Event>,
    saved: Option<WindowPlace>,
    theme: &theme::Theme,
) -> Result<Window, tao::error::OsError> {
    let monitors: Vec<Area> = event_loop
        .available_monitors()
        .map(|m| Area {
            x: m.position().x,
            y: m.position().y,
            w: m.size().width as i32,
            h: m.size().height as i32,
        })
        .collect();
    let place = saved.and_then(|s| {
        let clamp = |n: u32| i32::try_from(n).unwrap_or(i32::MAX);
        fit_window(
            Area {
                x: s.x,
                y: s.y,
                w: clamp(s.w),
                h: clamp(s.h),
            },
            &monitors,
        )
    });
    let icon = || Icon::from_resource(1, Some(PhysicalSize::new(32, 32))).ok();
    let (r, g, b) = theme::rgb(theme.colors.hondo);
    let mut builder = WindowBuilder::new()
        .with_title("Croon")
        .with_window_classname(system::WINDOW_CLASS)
        .with_window_icon(icon())
        .with_taskbar_icon(Icon::from_resource(1, Some(PhysicalSize::new(256, 256))).ok())
        .with_theme(Some(Theme::Dark))
        .with_background_color((r, g, b, 255))
        .with_min_inner_size(MIN_WINDOW)
        .with_inner_size(LogicalSize::new(1280.0, 800.0))
        .with_maximized(saved.is_some_and(|s| s.maximized));
    if let Some(place) = place {
        builder = builder
            .with_position(PhysicalPosition::new(place.x, place.y))
            .with_inner_size(PhysicalSize::new(place.w, place.h));
    }
    builder.build(event_loop)
}

/// Solo una base de datos dañada se aparta para empezar otra. Con cualquier otro problema (disco
/// lleno, archivo en uso) no se toca, y el historial de esta vez queda en memoria.
fn open_database(path: &Path) -> Connection {
    let open = || -> rusqlite::Result<Connection> {
        let db = Connection::open(path)?;
        db.busy_timeout(Duration::from_secs(2))?;
        history::create_table(&db)?;
        Ok(db)
    };
    let result = match open() {
        Err(error)
            if matches!(
                error.sqlite_error_code(),
                Some(ErrorCode::DatabaseCorrupt | ErrorCode::NotADatabase)
            ) =>
        {
            let kept = set_aside(path);
            system::log(&format!("historial dañado; copia guardada: {kept}"));
            open()
        }
        other => other,
    };
    result.unwrap_or_else(|_| {
        system::log("no se pudo abrir el historial: esta vez no se guarda");
        let db = Connection::open_in_memory().expect("SQLite no funciona");
        let _ = history::create_table(&db);
        db
    })
}

/// La renombra con la fecha, sin pisar nunca una copia anterior.
fn set_aside(path: &Path) -> bool {
    let date: String = Connection::open_in_memory()
        .and_then(|db| {
            db.query_row(
                "SELECT strftime('%Y%m%d-%H%M%S', 'now', 'localtime')",
                [],
                |r| r.get(0),
            )
        })
        .unwrap_or_else(|_| system::now().to_string());
    (0..100)
        .map(|n| {
            let copy = if n > 0 {
                format!("-{n}")
            } else {
                String::new()
            };
            path.with_extension(format!("db.{date}{copy}.bak"))
        })
        .find(|copy| !copy.exists())
        .is_some_and(|copy| fs::rename(path, copy).is_ok())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_damaged_database_is_set_aside() {
        let dir = std::env::temp_dir().join(format!("croon-base-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("croon.db");
        let names = || fs::read_dir(&dir).unwrap().count();
        for damaged in 1..=3 {
            fs::write(&path, "esto no es una base de datos ".repeat(99)).unwrap();
            drop(open_database(&path));
            assert_eq!(names(), damaged + 1, "una copia por cada daño");
        }
        // No se puede abrir, pero tampoco está dañada: se deja como está.
        let folder = dir.join("carpeta.db");
        fs::create_dir(&folder).unwrap();
        assert!(
            history::find(&open_database(&folder), &history::Query::default(), 0)
                .unwrap()
                .is_empty()
        );
        assert!(folder.is_dir());
        assert_eq!(names(), 5);
        fs::remove_dir_all(&dir).unwrap();
    }
}

//! Piezas de Windows: carpeta de datos, registro, avisos e instancia única.

use croon_core::{
    layout::Area,
    settings::WindowPlace,
    theme::{self, Theme},
};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    sync::{Mutex, OnceLock},
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use tao::{platform::windows::WindowExtWindows, window::Window};
use windows::{
    core::{w, BOOL, HSTRING, PCWSTR},
    Win32::{
        Foundation::{
            CloseHandle, GetLastError, ERROR_ALREADY_EXISTS, HANDLE, HWND, LPARAM, LRESULT, RECT,
            WPARAM,
        },
        Graphics::Gdi::{
            GetMonitorInfoW, MonitorFromRect, MonitorFromWindow, HMONITOR, MONITORINFO,
            MONITOR_DEFAULTTONEAREST,
        },
        System::Threading::{
            CreateMutexW, GetCurrentProcess, GetCurrentThreadId, TerminateProcess,
        },
        UI::{
            HiDpi::{
                AdjustWindowRectExForDpi, GetDpiForMonitor, GetDpiForWindow, MDT_EFFECTIVE_DPI,
            },
            Shell::{DefSubclassProc, SetWindowSubclass, ShellExecuteW},
            WindowsAndMessaging::*,
        },
    },
};

/// Clase de la ventana principal. El instalador también la usa para saber si Croon está abierto.
pub const WINDOW_CLASS: &str = "CroonVentanaPrincipal";
/// La de Cauce, el nombre anterior de la app.
const OLD_WINDOW_CLASS: &str = "CauceVentanaPrincipal";
const LOG_LIMIT: u64 = 1_000_000;

static LOG: OnceLock<Mutex<PathBuf>> = OnceLock::new();

pub fn data_dir() -> Option<PathBuf> {
    let dir = settle_data_dir(Path::new(&std::env::var_os("LOCALAPPDATA")?), 20);
    fs::create_dir_all(dir.join("web")).ok()?;
    Some(dir)
}

/// La app se llamaba Cauce: la primera vez se trae su carpeta entera, con la sesión y el
/// historial. Si algo la tiene en uso se sigue con ella, y se vuelve a intentar al abrir.
fn settle_data_dir(base: &Path, attempts: u32) -> PathBuf {
    let (dir, old) = (base.join("Croon"), base.join("Cauce"));
    if dir.exists() || !old.is_dir() {
        return dir;
    }
    for attempt in 0..attempts {
        if attempt > 0 {
            // WebView2 puede tardar en soltar sus archivos.
            std::thread::sleep(Duration::from_millis(250));
        }
        if fs::rename(&old, &dir).is_ok() {
            return dir;
        }
    }
    old
}

/// El historial, que en Cauce era cauce.db. Primero sus archivos auxiliares: si algo se corta a
/// medias, la próxima vez se termina sin perder nada. Si no se puede, se sigue con el de antes.
pub fn database_path(dir: &Path) -> PathBuf {
    let (new, old) = (dir.join("croon.db"), dir.join("cauce.db"));
    if new.exists() || !old.is_file() {
        return new;
    }
    for end in ["-wal", "-shm", "-journal", ""] {
        let from = dir.join(format!("cauce.db{end}"));
        if from.exists() && fs::rename(&from, dir.join(format!("croon.db{end}"))).is_err() {
            return old;
        }
    }
    new
}

/// Cauce y Croon no pueden usar a la vez los mismos datos.
pub fn old_version_open() -> bool {
    unsafe { FindWindowW(&HSTRING::from(OLD_WINDOW_CLASS), PCWSTR::null()).is_ok() }
}

pub fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() as i64)
}

pub fn start_log(dir: &Path) {
    let _ = LOG.set(Mutex::new(dir.join("registro.log")));
    std::panic::set_hook(Box::new(|info| {
        // Solo el lugar: el texto podría contener datos personales.
        let place = info
            .location()
            .map(|l| format!("{}:{}", l.file(), l.line()));
        log(&format!("fallo interno en {}", place.unwrap_or_default()));
    }));
}

/// Nunca se le pasan direcciones completas, títulos, cookies ni datos de la cuenta.
pub fn log(message: &str) {
    let Some(path) = LOG.get().and_then(|p| p.lock().ok()) else {
        return;
    };
    let line = format!("{} {}\n", now(), message.replace(['\r', '\n'], " "));
    let size = fs::metadata(&*path).map_or(0, |m| m.len());
    if size + line.len() as u64 > LOG_LIMIT {
        // Se conserva la mitad más reciente, desde el principio de una línea.
        let old = fs::read(&*path).unwrap_or_default();
        let half = &old[old.len().saturating_sub(LOG_LIMIT as usize / 2)..];
        let start = half
            .iter()
            .position(|b| *b == b'\n')
            .map_or(half.len(), |i| i + 1);
        let _ = fs::write(&*path, &half[start..]);
    }
    if let Ok(mut file) = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&*path)
    {
        let _ = file.write_all(line.as_bytes());
    }
}

/// True si esta es la primera instancia. Si no lo es, trae la otra ventana al frente.
pub fn claim_single_instance() -> bool {
    unsafe {
        // Si la otra se está cerrando su ventana ya no se ve: se espera a que termine y se
        // ocupa su sitio. Tarda como mucho lo que `exit_soon`.
        for _ in 0..80 {
            let mutex = CreateMutexW(None, false, w!("Local\\Croon.UnaSolaInstancia"));
            let taken = GetLastError() == ERROR_ALREADY_EXISTS;
            match mutex {
                // El propio identificador mantendría viva la marca de la otra.
                Ok(mutex) if taken => {
                    let _ = CloseHandle(mutex);
                }
                // Se deja abierto a propósito hasta que acabe el proceso.
                _ => return true,
            }
            let window = FindWindowW(&HSTRING::from(WINDOW_CLASS), PCWSTR::null())
                .ok()
                .filter(|window| IsWindowVisible(*window).as_bool() || in_tray(*window));
            if let Some(window) = window {
                show(window);
                return false;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        false
    }
}

const TRAY_MARK: PCWSTR = w!("Croon.JuntoAlReloj");

/// La ventana no se ve, pero Croon sigue abierto junto al reloj. Lo pregunta también otra instancia.
pub fn in_tray(window: HWND) -> bool {
    !unsafe { GetPropW(window, TRAY_MARK) }.is_invalid()
}

/// Minimizada además de oculta: así todo lo que descansa al minimizar descansa también aquí.
pub fn hide_in_tray(window: HWND) {
    unsafe {
        let _ = SetPropW(window, TRAY_MARK, Some(HANDLE(1 as _)));
        window_transitions(window, false);
        let _ = ShowWindow(window, SW_MINIMIZE);
        let _ = ShowWindow(window, SW_HIDE);
        window_transitions(window, true);
    }
}

pub fn leave_tray(window: HWND) {
    let _ = unsafe { RemovePropW(window, TRAY_MARK) };
}

/// Al frente, venga de donde venga.
pub fn show(window: HWND) {
    unsafe {
        if IsIconic(window).as_bool() {
            let _ = ShowWindow(window, SW_RESTORE);
        }
        let _ = SetForegroundWindow(window);
    }
}

/// Los datos propios ya están guardados. Si WebView2 se atasca al cerrarse, el proceso no
/// debe quedarse vivo e invisible: impediría volver a abrir Croon.
pub fn exit_soon() {
    std::thread::spawn(|| {
        std::thread::sleep(Duration::from_secs(4));
        log("WebView2 no terminó de cerrarse: se fuerza la salida");
        unsafe {
            let _ = TerminateProcess(GetCurrentProcess(), 0);
        }
    });
}

pub fn error_box(text: &str) {
    unsafe {
        MessageBoxW(
            None,
            &HSTRING::from(text),
            w!("Croon"),
            MB_OK | MB_ICONERROR,
        );
    }
}

/// Abre en el navegador del usuario. Quien llama ya comprobó que es http o https.
pub fn open_in_browser(url: &str) {
    let result = unsafe {
        ShellExecuteW(
            None,
            w!("open"),
            &HSTRING::from(url),
            PCWSTR::null(),
            PCWSTR::null(),
            SW_SHOWNORMAL,
        )
    };
    if result.0 as isize <= 32 {
        log("no se pudo abrir el navegador");
    }
}

/// Dónde quedaría la ventana sin maximizar ni minimizar.
pub fn window_place(window: HWND) -> Option<WindowPlace> {
    unsafe {
        let mut at = WINDOWPLACEMENT {
            length: size_of::<WINDOWPLACEMENT>() as u32,
            ..Default::default()
        };
        GetWindowPlacement(window, &mut at).ok()?;
        // Windows la da respecto a la zona sin barra de tareas, y con el marco incluido.
        let mut monitor = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        GetMonitorInfoW(
            MonitorFromWindow(window, MONITOR_DEFAULTTONEAREST),
            &mut monitor,
        )
        .ok()
        .ok()?;
        let mut frame = RECT::default();
        AdjustWindowRectExForDpi(
            &mut frame,
            WINDOW_STYLE(GetWindowLongPtrW(window, GWL_STYLE) as u32),
            false,
            WINDOW_EX_STYLE(GetWindowLongPtrW(window, GWL_EXSTYLE) as u32),
            GetDpiForWindow(window),
        )
        .ok()?;
        let r = at.rcNormalPosition;
        let inner = |outer: i32, frame: i32| u32::try_from(outer - frame).ok().filter(|n| *n > 0);
        Some(WindowPlace {
            x: r.left + monitor.rcWork.left - monitor.rcMonitor.left,
            y: r.top + monitor.rcWork.top - monitor.rcMonitor.top,
            w: inner(r.right - r.left, frame.right - frame.left)?,
            h: inner(r.bottom - r.top, frame.bottom - frame.top)?,
            maximized: at.showCmd == SW_SHOWMAXIMIZED.0 as u32
                || (at.showCmd == SW_SHOWMINIMIZED.0 as u32
                    && at.flags.contains(WPF_RESTORETOMAXIMIZED)),
        })
    }
}

fn area(r: RECT) -> Area {
    Area {
        x: r.left,
        y: r.top,
        w: r.right - r.left,
        h: r.bottom - r.top,
    }
}

/// Un monitor: su zona sin barra de tareas y sus puntos por pulgada.
#[derive(Debug, Clone, Copy)]
pub struct Screen {
    pub work: Area,
    pub dpi: u32,
}

impl Screen {
    pub fn scale(self) -> f64 {
        f64::from(self.dpi) / 96.0
    }

    fn of(handle: HMONITOR) -> Option<Self> {
        let mut monitor = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        let (mut dpi, mut same) = (96, 96);
        unsafe {
            GetMonitorInfoW(handle, &mut monitor).ok().ok()?;
            let _ = GetDpiForMonitor(handle, MDT_EFFECTIVE_DPI, &mut dpi, &mut same);
        }
        Some(Self {
            work: area(monitor.rcWork),
            dpi,
        })
    }

    /// El de la ventana, o el más cercano.
    pub fn of_window(window: HWND) -> Option<Self> {
        Self::of(unsafe { MonitorFromWindow(window, MONITOR_DEFAULTTONEAREST) })
    }

    /// El que más comparte con esa zona, o el más cercano.
    pub fn at(place: Area) -> Option<Self> {
        let rect = RECT {
            left: place.x,
            top: place.y,
            right: place.x + place.w,
            bottom: place.y + place.h,
        };
        Self::of(unsafe { MonitorFromRect(&rect, MONITOR_DEFAULTTONEAREST) })
    }
}

/// Si es la ventana con la que se está trabajando.
pub fn in_front(window: HWND) -> bool {
    unsafe { GetForegroundWindow() == window }
}

/// La ventana entera, con su marco.
pub fn window_area(window: HWND) -> Option<Area> {
    let mut rect = RECT::default();
    unsafe { GetWindowRect(window, &mut rect) }.ok()?;
    Some(area(rect))
}

pub fn move_window(window: HWND, to: Area) {
    let flags = SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOOWNERZORDER;
    if unsafe { SetWindowPos(window, None, to.x, to.y, to.w, to.h, flags) }.is_err() {
        log("no se pudo mover la ventana");
    }
}

/// Ancho y alto que añade el marco a lo de dentro, con el estilo que la ventana tiene ahora.
pub fn frame_size(window: HWND, dpi: u32) -> (i32, i32) {
    let mut frame = RECT::default();
    let read = unsafe {
        AdjustWindowRectExForDpi(
            &mut frame,
            WINDOW_STYLE(GetWindowLongPtrW(window, GWL_STYLE) as u32),
            false,
            WINDOW_EX_STYLE(GetWindowLongPtrW(window, GWL_EXSTYLE) as u32),
            dpi,
        )
    };
    if read.is_err() {
        return (0, 0);
    }
    (frame.right - frame.left, frame.bottom - frame.top)
}

/// La animación propia de Windows al maximizar o restaurar, que se cruzaría con la de Croon.
pub fn window_transitions(window: HWND, on: bool) {
    use windows::Win32::Graphics::Dwm::{DwmSetWindowAttribute, DWMWA_TRANSITIONS_FORCEDISABLED};
    let off = BOOL::from(!on);
    // SAFETY: el valor es un BOOL vivo durante la llamada y se da su tamaño exacto.
    let _ = unsafe {
        DwmSetWindowAttribute(
            window,
            DWMWA_TRANSITIONS_FORCEDISABLED,
            (&raw const off).cast(),
            size_of::<BOOL>() as u32,
        )
    };
}

/// Llama a `frame` a ritmo de pantalla mientras devuelva true. No espera al compositor: por
/// Escritorio remoto solo avisa unas diez veces por segundo.
pub fn each_frame(mut frame: impl FnMut() -> bool + Send + 'static) {
    std::thread::spawn(move || {
        while frame() {
            std::thread::sleep(Duration::from_millis(8));
        }
    });
}

/// Evita que una vista pinte encima de su hermana.
pub fn clip_siblings(window: HWND) {
    unsafe {
        let style = GetWindowLongPtrW(window, GWL_STYLE);
        SetWindowLongPtrW(window, GWL_STYLE, style | WS_CLIPSIBLINGS.0 as isize);
    }
}

/// tao recibe sus eventos en una ventana auxiliar que Windows da por visible. Un WM_CLOSE
/// dirigido a ella (taskkill, CloseMainWindow de .NET, administradores de ventanas) la destruye
/// y deja Croon sordo: ni eventos ni cierre. Aquí ese cierre pasa a la ventana principal.
pub fn guard_event_window(main: HWND) {
    unsafe {
        let _ = EnumThreadWindows(
            GetCurrentThreadId(),
            Some(guard_if_tao),
            LPARAM(main.0 as isize),
        );
    }
}

unsafe extern "system" fn guard_if_tao(window: HWND, main: LPARAM) -> BOOL {
    let mut name = [0u16; 64];
    let length = unsafe { GetClassNameW(window, &mut name) }.max(0) as usize;
    if String::from_utf16_lossy(&name[..length]) == "Tao Thread Event Target" {
        let _ = unsafe { SetWindowSubclass(window, Some(redirect_close), 1, main.0 as usize) };
    }
    true.into()
}

unsafe extern "system" fn redirect_close(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    _id: usize,
    main: usize,
) -> LRESULT {
    unsafe {
        if message == WM_CLOSE {
            let _ = PostMessageW(Some(HWND(main as _)), WM_CLOSE, WPARAM(0), LPARAM(0));
            return LRESULT(0);
        }
        DefSubclassProc(window, message, wparam, lparam)
    }
}

/// Los colores del tema en lo que Windows dibuja de una ventana: la barra de título (en Windows 10
/// no cambia) y el fondo que se ve hasta que las vistas se pintan.
pub fn paint_window(window: &Window, theme: &Theme) {
    // De aquí salen los botones de la barra bajo el mouse.
    window.set_theme(Some(if theme.light {
        tao::window::Theme::Light
    } else {
        tao::window::Theme::Dark
    }));
    let (r, g, b) = theme::rgb(theme.colors.hondo);
    window.set_background_color(Some((r, g, b, 255)));
    paint_title_bar(HWND(window.hwnd() as _), theme);
}

fn paint_title_bar(window: HWND, theme: &Theme) {
    use windows::Win32::Graphics::Dwm::{
        DwmSetWindowAttribute, DWMWA_BORDER_COLOR, DWMWA_CAPTION_COLOR, DWMWA_TEXT_COLOR,
    };
    let (bar, text) = (
        theme::colorref(theme.colors.hondo),
        theme::colorref(theme.colors.texto),
    );
    for (attribute, color) in [
        (DWMWA_CAPTION_COLOR, bar),
        (DWMWA_BORDER_COLOR, bar),
        (DWMWA_TEXT_COLOR, text),
    ] {
        // SAFETY: el valor es un COLORREF vivo durante la llamada y se da su tamaño exacto.
        let _ = unsafe {
            DwmSetWindowAttribute(
                window,
                attribute,
                (&raw const color).cast(),
                size_of::<u32>() as u32,
            )
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_old_data_folder_comes_along_once() {
        let base = std::env::temp_dir().join(format!("croon-datos-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let (dir, old) = (base.join("Croon"), base.join("Cauce"));
        fs::create_dir_all(old.join("web")).unwrap();
        fs::write(old.join("web/sesion"), "x").unwrap();
        // En uso: se sigue con la de antes, entera.
        let open = fs::File::open(old.join("web/sesion")).unwrap();
        assert_eq!(settle_data_dir(&base, 1), old);
        assert!(old.join("web/sesion").exists() && !dir.exists());
        drop(open);
        assert_eq!(settle_data_dir(&base, 1), dir);
        assert!(dir.join("web/sesion").exists() && !old.exists());
        // Con la nueva ya hecha, una vieja que reaparezca no la pisa.
        fs::create_dir_all(&old).unwrap();
        assert_eq!(settle_data_dir(&base, 1), dir);
        assert!(dir.join("web/sesion").exists() && old.exists());
        fs::remove_dir_all(&base).unwrap();
        assert_eq!(settle_data_dir(&base, 1), dir);
    }

    #[test]
    fn the_old_history_takes_the_new_name() {
        let dir = std::env::temp_dir().join(format!("croon-historial-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let read = |name: &str| fs::read_to_string(dir.join(name)).unwrap_or_default();
        assert_eq!(database_path(&dir), dir.join("croon.db"));
        fs::write(dir.join("cauce.db"), "historial").unwrap();
        fs::write(dir.join("cauce.db-wal"), "pendiente").unwrap();
        assert_eq!(database_path(&dir), dir.join("croon.db"));
        assert_eq!(
            (read("croon.db"), read("croon.db-wal")),
            ("historial".into(), "pendiente".into())
        );
        assert!(!dir.join("cauce.db").exists() && !dir.join("cauce.db-wal").exists());
        // Una vieja que reaparezca no pisa la nueva.
        fs::write(dir.join("cauce.db"), "otra").unwrap();
        assert_eq!(database_path(&dir), dir.join("croon.db"));
        assert_eq!(read("croon.db"), "historial");
        fs::remove_dir_all(&dir).unwrap();
    }
}

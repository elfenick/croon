//! Anterior, reproducir y siguiente en la vista previa de la barra de tareas.

use crate::{system, Event};
use croon_core::{
    lang::say,
    messages::{Command, PlayerState},
};
use tao::event_loop::EventLoopProxy;
use windows::{
    core::w,
    Win32::{
        Foundation::{HWND, LPARAM, LRESULT, WPARAM},
        System::{
            Com::{CoCreateInstance, CLSCTX_INPROC_SERVER},
            Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_DWORD},
        },
        UI::{
            HiDpi::{GetDpiForWindow, GetSystemMetricsForDpi},
            Shell::{
                DefSubclassProc, ITaskbarList3, SetWindowSubclass, TaskbarList, THBF_DISABLED,
                THBF_ENABLED, THBN_CLICKED, THB_FLAGS, THB_ICON, THB_TOOLTIP, THUMBBUTTON,
            },
            WindowsAndMessaging::{
                CreateIcon, DestroyIcon, RegisterWindowMessageW, HICON, SM_CXSMICON, WM_COMMAND,
                WM_SETTINGCHANGE,
            },
        },
    },
};

/// Identificadores de los botones. Lejos de cero para no coincidir con otras órdenes.
const PREV: u32 = 0xCA1;
const TOGGLE: u32 = 0xCA2;
const NEXT: u32 = 0xCA3;

/// Lo que enseñan los botones.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Look {
    pub playing: bool,
    /// Hay algo que reproducir o pausar.
    pub song: bool,
    /// Se puede cambiar de canción: durante un anuncio, o si no se sabe, no.
    pub skip: bool,
}

impl Look {
    pub fn of(state: Option<&PlayerState>) -> Self {
        state
            .filter(|state| !state.video_id.is_empty())
            .map_or_else(Self::default, |state| Self {
                playing: state.playing,
                song: true,
                skip: state.ad == Some(false),
            })
    }
}

pub struct Taskbar {
    window: HWND,
    list: Option<ITaskbarList3>,
    icons: Vec<HICON>,
    look: Look,
}

struct Listener {
    proxy: EventLoopProxy<Event>,
    ready: u32,
}

impl Taskbar {
    pub fn new(window: HWND, proxy: &EventLoopProxy<Event>) -> Self {
        unsafe {
            // Vive tanto como el proceso, igual que la ventana.
            let listener = Box::leak(Box::new(Listener {
                proxy: proxy.clone(),
                ready: RegisterWindowMessageW(w!("TaskbarButtonCreated")),
            }));
            let _ = SetWindowSubclass(window, Some(listen), 2, &raw const *listener as usize);
        }
        Self {
            window,
            list: None,
            icons: Vec::new(),
            look: Look::default(),
        }
    }

    /// Añade los botones. Si se reinicia el Explorador hay que hacerlo otra vez.
    pub fn attach(&mut self) {
        let list = || -> windows::core::Result<ITaskbarList3> {
            unsafe {
                let list: ITaskbarList3 =
                    CoCreateInstance(&TaskbarList, None, CLSCTX_INPROC_SERVER)?;
                list.HrInit()?;
                Ok(list)
            }
        };
        // Vuelve a pasar cada vez que la ventana sale de junto al reloj.
        for old in self.paint_icons() {
            let _ = unsafe { DestroyIcon(old) };
        }
        self.list = list()
            .and_then(|list| {
                unsafe { list.ThumbBarAddButtons(self.window, &self.buttons())? };
                Ok(list)
            })
            .ok();
        if self.list.is_none() {
            system::log("sin botones en la barra de tareas");
        }
    }

    pub fn update(&mut self, state: Option<&PlayerState>) {
        let look = Look::of(state);
        if look != self.look {
            self.look = look;
            self.send();
        }
    }

    pub fn repaint(&mut self) {
        if self.list.is_some() {
            let old = self.paint_icons();
            self.send();
            for icon in old {
                let _ = unsafe { DestroyIcon(icon) };
            }
        }
    }

    fn send(&self) {
        if let Some(list) = &self.list {
            let _ = unsafe { list.ThumbBarUpdateButtons(self.window, &self.buttons()) };
        }
    }

    /// Dibuja los iconos y devuelve los anteriores.
    fn paint_icons(&mut self) -> Vec<HICON> {
        let size = unsafe { GetSystemMetricsForDpi(SM_CXSMICON, GetDpiForWindow(self.window)) };
        let size = size.clamp(16, 64) as usize;
        // Los del tema claro van sobre blanco.
        let ink = if light_taskbar() { 0x20 } else { 0xff };
        let icons = [Shape::Prev, Shape::Play, Shape::Pause, Shape::Next]
            .iter()
            .filter_map(|shape| icon(&render(*shape, size, ink), size))
            .collect();
        std::mem::replace(&mut self.icons, icons)
    }

    fn buttons(&self) -> [THUMBBUTTON; 3] {
        let icon = |i: usize| self.icons.get(i).copied().unwrap_or_default();
        let button = |id, icon, tip: &str, enabled| {
            let mut button = THUMBBUTTON {
                dwMask: THB_ICON | THB_TOOLTIP | THB_FLAGS,
                iId: id,
                hIcon: icon,
                dwFlags: if enabled { THBF_ENABLED } else { THBF_DISABLED },
                ..Default::default()
            };
            for (to, from) in button.szTip.iter_mut().zip(tip.encode_utf16()) {
                *to = from;
            }
            button
        };
        let look = self.look;
        let (middle, tip) = if look.playing {
            (icon(2), say("Pause", "Pausar"))
        } else {
            (icon(1), say("Play", "Reproducir"))
        };
        [
            button(PREV, icon(0), say("Previous", "Anterior"), look.skip),
            button(TOGGLE, middle, tip, look.song),
            button(NEXT, icon(3), say("Next", "Siguiente"), look.skip),
        ]
    }
}

/// La orden de un botón, si el WM_COMMAND es de uno de ellos.
fn clicked(wparam: usize) -> Option<Command> {
    if (wparam >> 16) as u32 & 0xffff != THBN_CLICKED {
        return None;
    }
    match wparam as u32 & 0xffff {
        PREV => Some(Command::Prev),
        TOGGLE => Some(Command::Toggle),
        NEXT => Some(Command::Next),
        _ => None,
    }
}

unsafe extern "system" fn listen(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    _id: usize,
    listener: usize,
) -> LRESULT {
    // SAFETY: `new` lo dejó en memoria para siempre.
    let listener = unsafe { &*(listener as *const Listener) };
    if message == WM_COMMAND {
        if let Some(command) = clicked(wparam.0) {
            let _ = listener.proxy.send_event(Event::Media(command));
            return LRESULT(0);
        }
    } else if message == listener.ready && message != 0 {
        let _ = listener.proxy.send_event(Event::TaskbarReady);
    } else if message == WM_SETTINGCHANGE {
        let _ = listener.proxy.send_event(Event::TaskbarColors);
    }
    unsafe { DefSubclassProc(window, message, wparam, lparam) }
}

fn light_taskbar() -> bool {
    let (mut value, mut size) = (0u32, size_of::<u32>() as u32);
    let read = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            w!(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize"),
            w!("SystemUsesLightTheme"),
            RRF_RT_REG_DWORD,
            None,
            Some((&raw mut value).cast()),
            Some(&mut size),
        )
    };
    read.is_ok() && value == 1
}

#[derive(Debug, Clone, Copy)]
enum Shape {
    Prev,
    Play,
    Pause,
    Next,
}

impl Shape {
    /// En una cuadrícula de 24, con las mismas figuras que los botones de la interfaz.
    fn covers(self, x: f64, y: f64) -> bool {
        let bar =
            |from: f64, to: f64, top: f64| x >= from && x <= to && y >= top && y <= 24.0 - top;
        // Un triángulo con la base en `base` y la punta en `tip`, a media altura.
        let arrow = |base: f64, tip: f64, half: f64| {
            let along = (x - tip) / (base - tip);
            (0.0..=1.0).contains(&along) && (y - 12.0).abs() <= half * along
        };
        match self {
            Self::Prev => bar(4.0, 6.5, 5.0) || arrow(20.0, 8.0, 7.5),
            Self::Next => bar(17.5, 20.0, 5.0) || arrow(4.0, 16.0, 7.5),
            Self::Play => arrow(6.0, 20.0, 8.5),
            Self::Pause => bar(5.5, 10.0, 4.0) || bar(14.0, 18.5, 4.0),
        }
    }
}

/// Píxeles BGRA con los bordes suavizados.
fn render(shape: Shape, size: usize, ink: u8) -> Vec<u8> {
    const SAMPLES: usize = 6;
    let step = 24.0 / (size * SAMPLES) as f64;
    let at = |pixel: usize, sample: usize| ((pixel * SAMPLES + sample) as f64 + 0.5) * step;
    let mut out = Vec::with_capacity(size * size * 4);
    for py in 0..size {
        for px in 0..size {
            let hits = (0..SAMPLES * SAMPLES)
                .filter(|i| shape.covers(at(px, i % SAMPLES), at(py, i / SAMPLES)))
                .count();
            out.extend([ink, ink, ink, (hits * 255 / (SAMPLES * SAMPLES)) as u8]);
        }
    }
    out
}

fn icon(pixels: &[u8], size: usize) -> Option<HICON> {
    // Con 32 bits manda la transparencia de los píxeles; la máscara solo tiene que existir.
    let mask = vec![0u8; size.div_ceil(16) * 2 * size];
    unsafe {
        CreateIcon(
            None,
            size as i32,
            size as i32,
            1,
            32,
            mask.as_ptr(),
            pixels.as_ptr(),
        )
    }
    .ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_its_own_buttons_give_orders() {
        let press = |id: u32| clicked(((THBN_CLICKED << 16) | id) as usize);
        assert_eq!(press(PREV), Some(Command::Prev));
        assert_eq!(press(TOGGLE), Some(Command::Toggle));
        assert_eq!(press(NEXT), Some(Command::Next));
        assert_eq!(press(1), None);
        assert_eq!(clicked(NEXT as usize), None);
    }

    #[test]
    fn an_ad_or_the_doubt_disables_the_jumps() {
        let mut state = PlayerState {
            video_id: "a".into(),
            playing: true,
            ..Default::default()
        };
        for (ad, skip) in [(Some(true), false), (None, false), (Some(false), true)] {
            state.ad = ad;
            let look = Look::of(Some(&state));
            assert_eq!((look.song, look.playing, look.skip), (true, true, skip));
        }
        state.video_id.clear();
        assert_eq!(Look::of(Some(&state)), Look::default());
        assert_eq!(Look::of(None), Look::default());
    }

    #[test]
    fn the_icons_have_ink_inside_and_none_in_the_corners() {
        for shape in [Shape::Prev, Shape::Play, Shape::Pause, Shape::Next] {
            for size in [16, 20, 32] {
                let pixels = render(shape, size, 0xff);
                assert_eq!(pixels.len(), size * size * 4);
                let alpha: Vec<u8> = pixels.iter().skip(3).step_by(4).copied().collect();
                assert!(alpha.contains(&255), "{shape:?} {size}");
                assert_eq!(
                    (alpha[0], alpha[size * size - 1]),
                    (0, 0),
                    "{shape:?} {size}"
                );
            }
        }
    }
}

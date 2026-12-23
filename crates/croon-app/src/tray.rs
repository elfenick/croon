//! El icono junto al reloj, para que la música siga con la ventana cerrada. Es opcional.

use crate::{system, taskbar::Look, Event};
use croon_core::{
    lang::say,
    messages::{Command, PlayerState},
};
use std::cell::Cell;
use tao::event_loop::EventLoopProxy;
use windows::{
    core::{w, HSTRING, PCWSTR},
    Win32::{
        Foundation::{HWND, LPARAM, LRESULT, WPARAM},
        System::LibraryLoader::GetModuleHandleW,
        UI::{
            HiDpi::{GetDpiForWindow, GetSystemMetricsForDpi},
            Shell::{
                DefSubclassProc, SetWindowSubclass, Shell_NotifyIconW, NIF_ICON, NIF_MESSAGE,
                NIF_SHOWTIP, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_MODIFY, NIM_SETVERSION, NIN_SELECT,
                NOTIFYICONDATAW, NOTIFYICONDATAW_0, NOTIFYICON_VERSION_4,
            },
            WindowsAndMessaging::{
                AppendMenuW, CreatePopupMenu, DestroyMenu, LoadImageW, PostMessageW,
                RegisterWindowMessageW, SetForegroundWindow, SetMenuDefaultItem, TrackPopupMenuEx,
                HICON, IMAGE_ICON, LR_SHARED, MF_GRAYED, MF_SEPARATOR, MF_STRING, SM_CXSMICON,
                TPM_NONOTIFY, TPM_RETURNCMD, TPM_RIGHTBUTTON, WM_APP, WM_CONTEXTMENU, WM_NULL,
            },
        },
    },
};

const MESSAGE: u32 = WM_APP + 0x0CA;
const ICON: u32 = 1;
/// Con el teclado llega este aviso en lugar de NIN_SELECT.
const NIN_KEYSELECT: u32 = NIN_SELECT + 1;

#[derive(Debug, Clone, PartialEq)]
pub enum Ask {
    Show,
    Quit,
}

struct Listener {
    proxy: EventLoopProxy<Event>,
    /// El Explorador se ha reiniciado: el icono hay que ponerlo otra vez.
    restarted: u32,
    look: Cell<Look>,
}

pub struct Tray {
    window: HWND,
    listener: &'static Listener,
    tip: String,
    /// Se quiere tener puesto, aunque Windows no haya podido.
    wanted: bool,
    on: bool,
}

impl Tray {
    pub fn new(window: HWND, proxy: &EventLoopProxy<Event>) -> Self {
        // Vive tanto como el proceso, igual que la ventana.
        let listener: &'static Listener = Box::leak(Box::new(Listener {
            proxy: proxy.clone(),
            restarted: unsafe { RegisterWindowMessageW(w!("TaskbarCreated")) },
            look: Cell::default(),
        }));
        let data = std::ptr::from_ref(listener) as usize;
        let _ = unsafe { SetWindowSubclass(window, Some(listen), 3, data) };
        Self {
            window,
            listener,
            tip: "Croon".into(),
            wanted: false,
            on: false,
        }
    }

    /// El icono está puesto: cerrar la ventana no deja a nadie sin forma de volver.
    pub fn is_on(&self) -> bool {
        self.on
    }

    pub fn set(&mut self, on: bool) {
        self.wanted = on;
        if on == self.on {
            return;
        }
        if on {
            self.add();
        } else {
            let _ = unsafe { Shell_NotifyIconW(NIM_DELETE, &self.data()) };
            self.on = false;
        }
    }

    /// Tras reiniciarse el Explorador, si estaba puesto.
    pub fn again(&mut self) {
        if self.wanted {
            self.add();
        }
    }

    fn add(&mut self) {
        let data = self.data();
        self.on = unsafe { Shell_NotifyIconW(NIM_ADD, &data) }.as_bool()
            // Ya estaba: el Explorador avisa dos veces en algunos equipos.
            || unsafe { Shell_NotifyIconW(NIM_MODIFY, &data) }.as_bool();
        if self.on {
            let _ = unsafe { Shell_NotifyIconW(NIM_SETVERSION, &data) };
        } else {
            system::log("no se pudo poner el icono junto al reloj");
        }
    }

    pub fn update(&mut self, state: Option<&PlayerState>) {
        self.listener.look.set(Look::of(state));
        let tip = tip(state);
        if tip != self.tip {
            self.tip = tip;
            if self.on {
                let _ = unsafe { Shell_NotifyIconW(NIM_MODIFY, &self.data()) };
            }
        }
    }

    fn data(&self) -> NOTIFYICONDATAW {
        let mut data = NOTIFYICONDATAW {
            cbSize: size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: self.window,
            uID: ICON,
            uFlags: NIF_ICON | NIF_MESSAGE | NIF_TIP | NIF_SHOWTIP,
            uCallbackMessage: MESSAGE,
            hIcon: icon(self.window),
            Anonymous: NOTIFYICONDATAW_0 {
                uVersion: NOTIFYICON_VERSION_4,
            },
            ..Default::default()
        };
        // El último sitio se queda en cero, que es donde acaba el texto.
        let room = data.szTip.len() - 1;
        for (to, from) in data.szTip[..room].iter_mut().zip(self.tip.encode_utf16()) {
            *to = from;
        }
        data
    }
}

impl Drop for Tray {
    fn drop(&mut self) {
        self.set(false);
    }
}

/// Lo que se lee al pasar el mouse. Durante un anuncio, o si puede haberlo, solo el nombre.
fn tip(state: Option<&PlayerState>) -> String {
    let Some(state) = state.filter(|s| s.ad == Some(false) && !s.title.is_empty()) else {
        return "Croon".into();
    };
    let short = |text: &str| text.chars().take(50).collect::<String>();
    if state.artist.is_empty() {
        short(&state.title)
    } else {
        format!("{}\n{}", short(&state.title), short(&state.artist))
    }
}

fn icon(window: HWND) -> HICON {
    unsafe {
        let size = GetSystemMetricsForDpi(SM_CXSMICON, GetDpiForWindow(window));
        let module = GetModuleHandleW(None).unwrap_or_default();
        // El recurso 1 es el icono de Croon. Compartido: lo libera Windows.
        #[allow(clippy::manual_dangling_ptr)]
        LoadImageW(
            Some(module.into()),
            PCWSTR(1 as _),
            IMAGE_ICON,
            size,
            size,
            LR_SHARED,
        )
        .map(|handle| HICON(handle.0))
        .unwrap_or_default()
    }
}

const SHOW: u32 = 1;
const TOGGLE: u32 = 2;
const PREV: u32 = 3;
const NEXT: u32 = 4;
const QUIT: u32 = 5;

fn chosen(item: u32) -> Option<Event> {
    Some(match item {
        SHOW => Event::Tray(Ask::Show),
        TOGGLE => Event::Media(Command::Toggle),
        PREV => Event::Media(Command::Prev),
        NEXT => Event::Media(Command::Next),
        QUIT => Event::Tray(Ask::Quit),
        _ => return None,
    })
}

/// Se abre aquí, y no en el bucle de la app: mientras está a la vista, la app sigue atendiendo.
unsafe fn menu(window: HWND, look: Look, x: i32, y: i32) -> Option<Event> {
    unsafe {
        let menu = CreatePopupMenu().ok()?;
        let item = |id: u32, text: &str, on: bool| {
            let flags = if on { MF_STRING } else { MF_STRING | MF_GRAYED };
            let _ = AppendMenuW(menu, flags, id as usize, &HSTRING::from(text));
        };
        let line = || {
            let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
        };
        item(SHOW, say("Show Croon", "Mostrar Croon"), true);
        line();
        let toggle = if look.playing {
            say("Pause", "Pausar")
        } else {
            say("Play", "Reproducir")
        };
        item(TOGGLE, toggle, look.song);
        item(PREV, say("Previous", "Anterior"), look.skip);
        item(NEXT, say("Next", "Siguiente"), look.skip);
        line();
        item(QUIT, say("Quit", "Salir"), true);
        let _ = SetMenuDefaultItem(menu, SHOW, 0);
        // Sin esto, el menú no se cierra al hacer clic en otro sitio.
        let _ = SetForegroundWindow(window);
        let flags = TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON;
        let item = TrackPopupMenuEx(menu, flags.0, x, y, window, None);
        let _ = PostMessageW(Some(window), WM_NULL, WPARAM(0), LPARAM(0));
        let _ = DestroyMenu(menu);
        chosen(item.0 as u32)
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
    if message == MESSAGE {
        let event = match lparam.0 as u32 & 0xffff {
            NIN_SELECT | NIN_KEYSELECT => Some(Event::Tray(Ask::Show)),
            WM_CONTEXTMENU => {
                // Las dos mitades llevan signo: hay pantallas a la izquierda de la principal.
                let (x, y) = (wparam.0 as i16, (wparam.0 >> 16) as i16);
                unsafe { menu(window, listener.look.get(), x.into(), y.into()) }
            }
            _ => None,
        };
        if let Some(event) = event {
            let _ = listener.proxy.send_event(event);
        }
        return LRESULT(0);
    }
    if message == listener.restarted && message != 0 {
        let _ = listener.proxy.send_event(Event::TrayLost);
    }
    unsafe { DefSubclassProc(window, message, wparam, lparam) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tip_never_names_an_ad() {
        let mut state = PlayerState {
            title: "Uno".into(),
            artist: "Ana".into(),
            ad: Some(false),
            ..Default::default()
        };
        assert_eq!(tip(Some(&state)), "Uno\nAna");
        for ad in [Some(true), None] {
            state.ad = ad;
            assert_eq!(tip(Some(&state)), "Croon");
        }
        assert_eq!(tip(None), "Croon");
        state.ad = Some(false);
        state.title = "😀".repeat(200);
        assert!(tip(Some(&state)).encode_utf16().count() < 128);
    }

    #[test]
    fn closing_the_menu_does_nothing() {
        assert!(chosen(0).is_none());
        assert!(matches!(chosen(QUIT), Some(Event::Tray(Ask::Quit))));
    }
}

//! Cómo ve Windows a Croon: su identificador, su acceso directo y el nombre de su sonido.

use crate::system;
use std::{collections::HashMap, time::Duration};
use windows::{
    core::{w, Interface, Result, HSTRING, PCWSTR},
    Win32::{
        Foundation::CloseHandle,
        Media::Audio::{
            eMultimedia, eRender, IAudioSessionControl2, IAudioSessionManager2,
            IMMDeviceEnumerator, MMDeviceEnumerator,
        },
        Storage::EnhancedStorage::PKEY_AppUserModel_ID,
        System::{
            Com::{
                CoCreateInstance, CoInitializeEx, CoUninitialize, IPersistFile,
                StructuredStorage::PROPVARIANT, CLSCTX_ALL, COINIT_MULTITHREADED, STGM_READWRITE,
            },
            Diagnostics::ToolHelp::{
                CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W,
                TH32CS_SNAPPROCESS,
            },
        },
        UI::Shell::{
            IShellLinkW, PropertiesSystem::IPropertyStore, SetCurrentProcessExplicitAppUserModelID,
            ShellLink,
        },
    },
};

const APP_ID: PCWSTR = w!("Croon.Reproductor");

pub fn claim() {
    unsafe {
        let _ = SetCurrentProcessExplicitAppUserModelID(APP_ID);
    }
}

/// Une el acceso directo con el identificador: de ahí saca Windows el nombre y el icono.
pub fn stamp_shortcut(path: &str) -> Result<()> {
    unsafe {
        CoInitializeEx(None, COINIT_MULTITHREADED).ok()?;
        let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_ALL)?;
        let file: IPersistFile = link.cast()?;
        file.Load(&HSTRING::from(path), STGM_READWRITE)?;
        let store: IPropertyStore = link.cast()?;
        store.SetValue(
            &PKEY_AppUserModel_ID,
            &PROPVARIANT::from("Croon.Reproductor"),
        )?;
        store.Commit()?;
        file.Save(PCWSTR::null(), true)
    }
}

/// El sonido sale de un proceso de WebView2 y Windows lo mostraría con ese nombre. La sesión
/// de audio aparece un poco después de que empiece a sonar, así que se mira varias veces.
pub fn name_sound() {
    std::thread::spawn(|| unsafe {
        if CoInitializeEx(None, COINIT_MULTITHREADED).is_err() {
            return;
        }
        for _ in 0..6 {
            std::thread::sleep(Duration::from_millis(700));
            match name_sessions() {
                Ok(true) => break,
                Ok(false) => {}
                Err(_) => {
                    system::log("no se pudo poner nombre al sonido");
                    break;
                }
            }
        }
        CoUninitialize();
    });
}

/// Devuelve true si ha encontrado sonido de Croon.
unsafe fn name_sessions() -> Result<bool> {
    let parents = parents()?;
    let icon = std::env::current_exe()
        .map(|exe| format!("{},-1", exe.display()))
        .unwrap_or_default();
    let devices: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
    let manager: IAudioSessionManager2 = devices
        .GetDefaultAudioEndpoint(eRender, eMultimedia)?
        .Activate(CLSCTX_ALL, None)?;
    let sessions = manager.GetSessionEnumerator()?;
    let mut found = false;
    for i in 0..sessions.GetCount()? {
        let session = sessions.GetSession(i)?;
        let process = session.cast::<IAudioSessionControl2>()?.GetProcessId();
        if process.is_ok_and(|id| descends(&parents, id, std::process::id())) {
            session.SetDisplayName(w!("Croon"), std::ptr::null())?;
            session.SetIconPath(&HSTRING::from(&icon), std::ptr::null())?;
            found = true;
        }
    }
    Ok(found)
}

unsafe fn parents() -> Result<HashMap<u32, u32>> {
    let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0)?;
    let mut entry = PROCESSENTRY32W {
        dwSize: size_of::<PROCESSENTRY32W>() as u32,
        ..Default::default()
    };
    let mut all = HashMap::new();
    let mut more = Process32FirstW(snapshot, &mut entry);
    while more.is_ok() {
        all.insert(entry.th32ProcessID, entry.th32ParentProcessID);
        more = Process32NextW(snapshot, &mut entry);
    }
    let _ = CloseHandle(snapshot);
    Ok(all)
}

fn descends(parents: &HashMap<u32, u32>, mut id: u32, ancestor: u32) -> bool {
    // Con tope: Windows reutiliza los números y podría haber un ciclo.
    for _ in 0..8 {
        if id == ancestor {
            return true;
        }
        match parents.get(&id) {
            Some(parent) if *parent != 0 => id = *parent,
            _ => return false,
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_own_processes_are_renamed() {
        let tree = HashMap::from([(30, 20), (20, 10), (10, 1), (40, 1), (51, 50), (50, 51)]);
        assert!(descends(&tree, 30, 10) && descends(&tree, 10, 10));
        assert!(!descends(&tree, 40, 10) && !descends(&tree, 51, 10));
    }
}

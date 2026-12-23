//! Ajustes en JSON con escritura atómica. Un archivo dañado se aparta como .bak.

use crate::{
    lang::Language,
    theme::{self, Theme},
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{fs, io, io::Write, path::Path};

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Hotkeys {
    pub toggle: String,
    pub next: String,
    pub prev: String,
    pub volume_up: String,
    pub volume_down: String,
    pub like: String,
}

impl Default for Hotkeys {
    fn default() -> Self {
        let k = |n: u8| format!("Ctrl+Alt+F{n}");
        Self {
            toggle: k(9),
            next: k(10),
            prev: k(8),
            volume_up: k(12),
            volume_down: k(11),
            like: k(7),
        }
    }
}

impl Hotkeys {
    /// Nombre de cada acción en el contrato y su atajo.
    pub fn entries(&self) -> [(&'static str, &str); 6] {
        [
            ("toggle", &self.toggle),
            ("next", &self.next),
            ("prev", &self.prev),
            ("volumeUp", &self.volume_up),
            ("volumeDown", &self.volume_down),
            ("like", &self.like),
        ]
    }
}

/// Por qué no funciona un atajo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum HotkeyReason {
    /// No es una combinación válida.
    Invalid,
    /// Ctrl+Alt es AltGr: robaría símbolos como @ al escribir en cualquier programa.
    AltGr,
    /// Ya la usa otra acción de Croon.
    Repeated,
    /// Windows no la concede: la tiene otro programa.
    InUse,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct HotkeyError {
    pub action: &'static str,
    pub reason: HotkeyReason,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Settings {
    pub hotkeys: Hotkeys,
    /// Mostrar la letra. Apagada, tampoco se busca.
    pub lyrics: bool,
    /// Preferir la canción al vídeo. Solo con Premium.
    pub songs: bool,
    /// Dar a la página el aspecto de Croon, salvo durante los anuncios.
    pub dress: bool,
    /// El modo mini queda encima de las demás ventanas.
    pub pin: bool,
    /// Buscar versiones nuevas una vez al día y avisar.
    pub updates: bool,
    /// Al cerrar la ventana, seguir junto al reloj.
    pub tray: bool,
    /// El tema de color, por su id. Siempre es uno de los que hay.
    pub theme: String,
    /// "en" o "es".
    pub language: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            hotkeys: Hotkeys::default(),
            lyrics: false,
            songs: true,
            dress: true,
            pin: true,
            updates: true,
            tray: false,
            theme: theme::DEFAULT.to_owned(),
            language: Language::default().id().to_owned(),
        }
    }
}

impl Settings {
    /// Cada dato ausente o de tipo incorrecto toma su valor por defecto.
    pub fn from_value(value: &Value) -> Self {
        let defaults = Hotkeys::default();
        let key = |name: &str, default: String| {
            value["hotkeys"][name]
                .as_str()
                .map(|s| s.trim().chars().take(60).collect())
                .unwrap_or(default)
        };
        Self {
            hotkeys: Hotkeys {
                toggle: key("toggle", defaults.toggle),
                next: key("next", defaults.next),
                prev: key("prev", defaults.prev),
                volume_up: key("volumeUp", defaults.volume_up),
                volume_down: key("volumeDown", defaults.volume_down),
                like: key("like", defaults.like),
            },
            lyrics: value["lyrics"].as_bool().unwrap_or(false),
            songs: value["songs"].as_bool().unwrap_or(true),
            dress: value["dress"].as_bool().unwrap_or(true),
            pin: value["pin"].as_bool().unwrap_or(true),
            updates: value["updates"].as_bool().unwrap_or(true),
            tray: value["tray"].as_bool().unwrap_or(false),
            theme: theme::find(value["theme"].as_str().unwrap_or(theme::DEFAULT))
                .id
                .to_owned(),
            language: Language::from_id(value["language"].as_str().unwrap_or_default())
                .id()
                .to_owned(),
        }
    }

    pub fn language(&self) -> Language {
        Language::from_id(&self.language)
    }

    pub fn theme(&self) -> &'static Theme {
        theme::find(&self.theme)
    }
}

/// Posición de la ventana en píxeles físicos. No forma parte del contrato con la interfaz.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct WindowPlace {
    pub x: i32,
    pub y: i32,
    pub w: u32,
    pub h: u32,
    pub maximized: bool,
}

/// Contenido de ajustes.json.
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
pub struct Stored {
    #[serde(flatten)]
    pub settings: Settings,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub window: Option<WindowPlace>,
    /// Esquina del modo mini, en píxeles físicos.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mini: Option<(i32, i32)>,
    /// La última vez la cuenta era Premium. Solo decide el aspecto inicial de la página.
    pub premium_seen: bool,
    /// El archivo existe pero no se pudo leer: guardar encima borraría los ajustes de verdad.
    #[serde(skip)]
    pub locked: bool,
}

/// Nunca falla. Devuelve true si el archivo estaba dañado y se guardó aparte.
pub fn load(path: &Path) -> (Stored, bool) {
    let mut tries = 0;
    let bytes = loop {
        match fs::read(path) {
            Ok(bytes) => break bytes,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return (Stored::default(), false),
            // Otro programa, como un antivirus, puede tenerlo ocupado un momento.
            Err(_) if tries < 10 => {
                tries += 1;
                std::thread::sleep(std::time::Duration::from_millis(50));
            }
            Err(_) => {
                let locked = Stored {
                    locked: true,
                    ..Stored::default()
                };
                return (locked, false);
            }
        }
    };
    match serde_json::from_slice::<Value>(&bytes) {
        Ok(value) if value.is_object() => {
            let stored = Stored {
                settings: Settings::from_value(&value),
                window: serde_json::from_value(value["window"].clone()).ok(),
                mini: serde_json::from_value(value["mini"].clone()).ok(),
                premium_seen: value["premium_seen"].as_bool().unwrap_or(false),
                locked: false,
            };
            (stored, false)
        }
        _ => {
            let _ = fs::rename(path, path.with_extension("json.bak"));
            (Stored::default(), true)
        }
    }
}

/// Escribe en un archivo temporal y lo cambia por el definitivo.
pub fn save(path: &Path, stored: &Stored) -> io::Result<()> {
    if stored.locked {
        return Ok(());
    }
    let temporary = path.with_extension("json.tmp");
    let mut file = fs::File::create(&temporary)?;
    file.write_all(&serde_json::to_vec_pretty(stored)?)?;
    file.sync_all()?;
    drop(file);
    fs::rename(&temporary, path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::path::PathBuf;

    fn folder(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("croon-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn default_json_is_the_contract() {
        let expected = json!({"hotkeys":{"toggle":"Ctrl+Alt+F9","next":"Ctrl+Alt+F10",
            "prev":"Ctrl+Alt+F8","volumeUp":"Ctrl+Alt+F12","volumeDown":"Ctrl+Alt+F11",
            "like":"Ctrl+Alt+F7"},"lyrics":false,"songs":true,"dress":true,"pin":true,"updates":true,"tray":false,"theme":"croon","language":"en"});
        assert_eq!(serde_json::to_value(Settings::default()).unwrap(), expected);
        assert_eq!(Settings::from_value(&expected), Settings::default());
    }

    #[test]
    fn bad_fields_fall_back_one_by_one() {
        let s = Settings::from_value(&json!({"hotkeys":{"next":"Alt+N","prev":7},"songs":false}));
        assert_eq!(s.hotkeys.next, "Alt+N");
        assert_eq!(s.hotkeys.prev, "Ctrl+Alt+F8");
        assert!(!s.songs);
        assert_eq!(
            Settings::from_value(&json!({"hotkeys":[]})),
            Settings::default()
        );
    }

    #[test]
    fn only_known_themes_are_accepted() {
        let theme = |value| Settings::from_value(&json!({ "theme": value })).theme;
        assert_eq!(theme(json!("nube")), "nube");
        for bad in [
            json!("otro"),
            json!("NUBE"),
            json!(""),
            json!(7),
            json!(null),
        ] {
            assert_eq!(theme(bad), theme::DEFAULT);
        }
    }

    #[test]
    fn saves_and_loads() {
        let path = folder("guardar").join("ajustes.json");
        assert_eq!(load(&path), (Stored::default(), false));
        let mut stored = Stored::default();
        stored.settings.tray = true;
        stored.settings.theme = "vela".into();
        stored.settings.language = "es".into();
        stored.settings.lyrics = true;
        stored.settings.dress = false;
        stored.settings.songs = false;
        stored.settings.updates = false;
        stored.premium_seen = true;
        stored.window = Some(WindowPlace {
            x: -5,
            y: 6,
            w: 900,
            h: 700,
            maximized: true,
        });
        save(&path, &stored).unwrap();
        save(&path, &stored).unwrap();
        assert_eq!(load(&path), (stored, false));
        assert!(!path.with_extension("json.tmp").exists());
    }

    #[test]
    fn damaged_file_is_kept_aside() {
        let path = folder("roto").join("ajustes.json");
        for bad in ["{\"river\":fal", "[]", ""] {
            fs::write(&path, bad).unwrap();
            assert_eq!(load(&path), (Stored::default(), true));
            assert_eq!(
                fs::read_to_string(path.with_extension("json.bak")).unwrap(),
                bad
            );
            assert!(!path.exists());
        }
    }
}

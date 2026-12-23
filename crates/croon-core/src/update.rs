//! Versiones nuevas: qué dice el aviso publicado, si interesa y qué texto va firmado.
//! Aquí no hay red ni cifrado: quien descarga comprueba la firma antes de creer nada.

use serde::Serialize;
use serde_json::{json, Value};

/// Un instalador ocupa unos 3 MB. Más que esto no es uno de Croon.
pub const MAX_SIZE: u64 = 60_000_000;

/// `actualizacion.json`, publicado junto a cada instalador.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Manifest {
    pub version: String,
    pub size: u64,
    /// SHA-256 del instalador, en hexadecimal.
    pub sha256: String,
    /// ECDSA P-256 sobre `signed_text`, en hexadecimal.
    pub signature: String,
}

impl Manifest {
    pub fn parse(raw: &[u8]) -> Option<Self> {
        let value: Value = serde_json::from_slice(raw).ok()?;
        let text = |name: &str| value[name].as_str().map(str::to_owned);
        let found = Self {
            version: text("version")?,
            size: value["size"].as_u64()?,
            sha256: text("sha256")?.to_ascii_lowercase(),
            signature: text("signature")?.to_ascii_lowercase(),
        };
        let sound = numbers(&found.version).is_some()
            && (1..=MAX_SIZE).contains(&found.size)
            && from_hex(&found.sha256).is_some_and(|b| b.len() == 32)
            && from_hex(&found.signature).is_some_and(|b| b.len() == 64);
        sound.then_some(found)
    }

    /// La versión va dentro: así un instalador antiguo no puede pasar por nuevo.
    pub fn signed_text(&self) -> String {
        format!("croon\n{}\n{}\n{}\n", self.version, self.size, self.sha256)
    }

    /// Solo interesa hacia delante: nunca se vuelve a una versión anterior.
    pub fn is_newer_than(&self, current: &str) -> bool {
        match (numbers(&self.version), numbers(current)) {
            (Some(new), Some(old)) => new > old,
            _ => false,
        }
    }

    pub fn installer(&self) -> String {
        format!("Croon-{}-instalador.exe", self.version)
    }
}

/// Exactamente tres números, sin adornos: la versión acaba en direcciones y nombres de archivo.
fn numbers(version: &str) -> Option<[u32; 3]> {
    let mut parts = version.split('.').map(|part| {
        let plain = (1..=6).contains(&part.len()) && part.bytes().all(|b| b.is_ascii_digit());
        plain.then(|| part.parse().ok()).flatten()
    });
    let found = [parts.next()??, parts.next()??, parts.next()??];
    parts.next().is_none().then_some(found)
}

pub fn from_hex(text: &str) -> Option<Vec<u8>> {
    if !text.len().is_multiple_of(2) || !text.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    (0..text.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&text[i..i + 2], 16).ok())
        .collect()
}

pub fn to_hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Lo que la interfaz enseña.
#[derive(Debug, Clone, PartialEq, Default)]
pub enum Update {
    /// Esta compilación no sabe dónde buscar.
    #[default]
    Off,
    Idle,
    Checking,
    /// Se acaba de comprobar y no hay nada más nuevo.
    Current,
    Available {
        version: String,
        size: u64,
    },
    Downloading {
        version: String,
        /// De 0 a 1.
        progress: f64,
    },
    /// Descargada y comprobada: Croon se cierra para dejar paso al instalador.
    Closing {
        version: String,
    },
    Failed {
        /// La que se estaba instalando. None: falló la búsqueda.
        version: Option<String>,
        reason: Failure,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Failure {
    Network,
    /// La firma o la suma no coinciden: no se usa.
    NotGenuine,
    Disk,
    Installer,
}

impl Update {
    pub fn to_json(&self) -> Value {
        let mut value = match self {
            Self::Off => json!({"kind": "off"}),
            Self::Idle => json!({"kind": "idle"}),
            Self::Checking => json!({"kind": "checking"}),
            Self::Current => json!({"kind": "current"}),
            Self::Available { version, size } => {
                json!({"kind": "available", "version": version, "size": size})
            }
            Self::Downloading { version, progress } => {
                json!({"kind": "downloading", "version": version, "progress": progress})
            }
            Self::Closing { version } => json!({"kind": "closing", "version": version}),
            Self::Failed { version, reason } => {
                json!({"kind": "failed", "version": version, "reason": reason})
            }
        };
        value["type"] = json!("update");
        value
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn raw(version: &str, size: u64) -> Vec<u8> {
        json!({"version": version, "size": size, "sha256": "AB".repeat(32), "signature": "0f".repeat(64)})
            .to_string()
            .into_bytes()
    }

    #[test]
    fn reads_a_sound_notice() {
        let m = Manifest::parse(&raw("0.3.0", 2_500_000)).unwrap();
        assert_eq!(m.installer(), "Croon-0.3.0-instalador.exe");
        assert_eq!(
            m.signed_text(),
            format!("croon\n0.3.0\n2500000\n{}\n", "ab".repeat(32))
        );
    }

    #[test]
    fn refuses_odd_notices() {
        for version in [
            "",
            "1",
            "1.2",
            "1.2.3.4",
            "1.2.x",
            "../1.2",
            "1.2.3/..",
            "+1.2.3",
            "1.2.3-beta",
            "1.2.1234567",
        ] {
            assert_eq!(Manifest::parse(&raw(version, 10)), None, "{version}");
        }
        assert_eq!(Manifest::parse(&raw("1.2.3", 0)), None);
        assert_eq!(Manifest::parse(&raw("1.2.3", MAX_SIZE + 1)), None);
        assert_eq!(Manifest::parse(b"<html>"), None);
        assert_eq!(
            Manifest::parse(br#"{"version":"1.2.3","size":5,"sha256":"ab","signature":"cd"}"#),
            None
        );
    }

    #[test]
    fn only_moves_forward() {
        let newer = |v: &str, than: &str| Manifest::parse(&raw(v, 10)).unwrap().is_newer_than(than);
        assert!(newer("0.3.0", "0.2.9") && newer("0.10.0", "0.9.9") && newer("1.0.0", "0.99.99"));
        assert!(!newer("0.3.0", "0.3.0") && !newer("0.2.9", "0.3.0") && !newer("0.3.1", "raro"));
    }

    #[test]
    fn hexadecimal_round_trip() {
        assert_eq!(from_hex("00ff7a"), Some(vec![0, 255, 122]));
        assert_eq!(to_hex(&[0, 255, 122]), "00ff7a");
        assert_eq!(
            (from_hex("0"), from_hex("zz"), from_hex("ñ")),
            (None, None, None)
        );
    }

    #[test]
    fn tells_the_interface() {
        let failed = Update::Failed {
            version: None,
            reason: Failure::NotGenuine,
        };
        assert_eq!(
            failed.to_json(),
            json!({"type":"update","kind":"failed","version":null,"reason":"notGenuine"})
        );
    }
}

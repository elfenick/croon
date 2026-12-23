//! Busca versiones nuevas en GitHub, las descarga y comprueba que son auténticas.
//! No envía nada: solo pide dos archivos públicos.

use crate::{lrclib, system, Event};
use croon_core::update::{from_hex, to_hex, Failure, Manifest, Update};
use std::{
    fs,
    io::Read,
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::Command,
    sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender},
    time::Duration,
};
use tao::event_loop::EventLoopProxy;
use windows::Win32::Security::Cryptography::{
    BCryptDestroyKey, BCryptHash, BCryptImportKeyPair, BCryptVerifySignature,
    BCRYPT_ECCPUBLIC_BLOB, BCRYPT_ECDSA_P256_ALG_HANDLE, BCRYPT_FLAGS, BCRYPT_KEY_HANDLE,
    BCRYPT_SHA256_ALG_HANDLE,
};

/// usuario/repositorio en GitHub. Vacío: Croon no busca versiones.
const REPO: &str = "elfenick/croon";
/// Clave pública con la que se comprueba cada versión. La privada no está en el repositorio:
/// la guarda quien publica (scripts/firmar.ps1).
const PUBLIC_KEY: &str = "db0fefb59f1648fbc013676c583ae6df4a48a76cad45bf92d6dcd3682ac0745c43bd57cad60c21a3c779a66339a7c32f5dfc4c84bda6dc41a9d2a386eae7f99a";

const CURRENT: &str = env!("CARGO_PKG_VERSION");
const DAY: Duration = Duration::from_secs(24 * 60 * 60);
/// Al abrir, primero la música.
const FIRST_LOOK: Duration = Duration::from_secs(15);
const NEXT_LOOK: Duration = Duration::from_secs(60 * 60);

pub enum Ask {
    /// Avisar o no de versiones nuevas.
    Enabled(bool),
    Check,
    Install,
}

/// Dirección de las versiones publicadas. Las compilaciones de prueba aceptan otra.
fn releases() -> Option<String> {
    #[cfg(debug_assertions)]
    if let Ok(other) = std::env::var("CROON_PRUEBA_VERSIONES") {
        return Some(other);
    }
    (!REPO.is_empty()).then(|| format!("https://github.com/{REPO}/releases"))
}

/// Página con lo que cambia en esa versión.
pub fn notes_page(version: &str) -> Option<String> {
    Some(format!("{}/tag/v{version}", releases()?))
}

pub fn start(dir: &Path, enabled: bool, proxy: EventLoopProxy<Event>) -> Sender<Ask> {
    let (sender, receiver) = channel();
    if let Some(releases) = releases() {
        let worker = Worker {
            releases,
            dir: dir.join("actualizacion"),
            enabled,
            known: None,
            proxy,
        };
        std::thread::spawn(move || worker.run(&receiver));
    }
    sender
}

struct Worker {
    releases: String,
    dir: PathBuf,
    enabled: bool,
    /// La última versión nueva y auténtica que se conoce.
    known: Option<Manifest>,
    proxy: EventLoopProxy<Event>,
}

impl Worker {
    fn run(mut self, receiver: &Receiver<Ask>) {
        // Lo que se supo la última vez vale hasta la próxima comprobación.
        self.known = fs::read(self.notice())
            .ok()
            .and_then(|raw| newer(&raw).ok()?);
        self.rest();
        let mut wait = FIRST_LOOK;
        loop {
            match receiver.recv_timeout(wait) {
                Ok(Ask::Enabled(on)) => {
                    if on != self.enabled {
                        self.enabled = on;
                        self.rest();
                    }
                    continue;
                }
                Ok(Ask::Check) => self.check(true),
                Ok(Ask::Install) => self.install(),
                Err(RecvTimeoutError::Timeout) => {
                    self.tidy();
                    if self.enabled && self.due() {
                        self.check(false);
                    }
                }
                Err(RecvTimeoutError::Disconnected) => return,
            }
            wait = NEXT_LOOK;
        }
    }

    fn tell(&self, update: Update) {
        let _ = self.proxy.send_event(Event::Update(update));
    }

    fn rest(&self) {
        self.tell(match &self.known {
            Some(new) if self.enabled => available(new),
            _ => Update::Idle,
        });
    }

    /// Lo último que publicó GitHub. Su fecha dice cuándo se preguntó.
    fn notice(&self) -> PathBuf {
        self.dir.join("aviso.json")
    }

    fn due(&self) -> bool {
        let asked = fs::metadata(self.notice()).and_then(|m| m.modified());
        // Una fecha futura es un reloj cambiado: se pregunta.
        asked.map_or(true, |at| at.elapsed().map_or(true, |age| age >= DAY))
    }

    /// Instaladores de otras veces. Justo después de actualizar aún puede estar en uso.
    fn tidy(&self) {
        for entry in fs::read_dir(&self.dir).into_iter().flatten().flatten() {
            if entry.file_name().to_string_lossy().ends_with(".exe") {
                let _ = fs::remove_file(entry.path());
            }
        }
    }

    /// `asked`: lo pide una persona, así que se le contesta también si falla o no hay nada.
    fn check(&mut self, asked: bool) {
        if asked {
            self.tell(Update::Checking);
        }
        let address = format!("{}/latest/download/actualizacion.json", self.releases);
        let found = download(&address, 10, 10_000, |_| ()).and_then(|raw| {
            let newer = newer(&raw)?;
            let _ = fs::create_dir_all(&self.dir);
            let _ = fs::write(self.notice(), &raw);
            Ok(newer)
        });
        match found {
            Ok(newer) => {
                system::log(match newer {
                    Some(_) => "hay una versión nueva",
                    None => "no hay versiones nuevas",
                });
                self.known = newer;
                match &self.known {
                    Some(new) => self.tell(available(new)),
                    None if asked => self.tell(Update::Current),
                    None => self.tell(Update::Idle),
                }
            }
            Err(reason) => {
                system::log(&format!("no se pudo buscar una versión nueva: {reason:?}"));
                if asked {
                    self.tell(Update::Failed {
                        version: None,
                        reason,
                    });
                }
            }
        }
    }

    fn install(&mut self) {
        let Some(new) = self.known.clone() else {
            return self.rest();
        };
        let version = new.version.clone();
        match self.fetch(&new) {
            Ok(path) => {
                system::log("versión nueva descargada y comprobada");
                let _ = self.proxy.send_event(Event::UpdateReady { version, path });
            }
            Err(reason) => {
                system::log(&format!("no se pudo actualizar: {reason:?}"));
                self.tell(Update::Failed {
                    version: Some(version),
                    reason,
                });
            }
        }
    }

    fn fetch(&self, new: &Manifest) -> Result<PathBuf, Failure> {
        let tell = |progress: f64| {
            self.tell(Update::Downloading {
                version: new.version.clone(),
                progress,
            });
        };
        tell(0.0);
        let address = format!(
            "{}/download/v{}/{}",
            self.releases,
            new.version,
            new.installer()
        );
        let mut told = 0;
        let bytes = download(&address, 900, new.size, |read| {
            let step = read * 50 / new.size.max(1);
            if step > told {
                told = step;
                tell(read as f64 / new.size as f64);
            }
        })?;
        let sum = sha256(&bytes).map(|hash| to_hex(&hash));
        if bytes.len() as u64 != new.size || sum.as_ref() != Some(&new.sha256) {
            return Err(Failure::NotGenuine);
        }
        let path = self.dir.join(new.installer());
        fs::create_dir_all(&self.dir)
            .and_then(|()| fs::write(&path, &bytes))
            .map_err(|_| Failure::Disk)?;
        Ok(path)
    }
}

/// Ok(None): auténtico, pero no más nuevo que este Croon.
fn newer(raw: &[u8]) -> Result<Option<Manifest>, Failure> {
    let manifest = Manifest::parse(raw).ok_or(Failure::NotGenuine)?;
    if !genuine(&manifest, PUBLIC_KEY) {
        return Err(Failure::NotGenuine);
    }
    Ok(manifest.is_newer_than(CURRENT).then_some(manifest))
}

fn available(new: &Manifest) -> Update {
    Update::Available {
        version: new.version.clone(),
        size: new.size,
    }
}

/// Deja el relevo al instalador: espera a que Croon se cierre, cambia los archivos y lo abre.
pub fn run_installer(path: &Path) -> bool {
    let mut command = Command::new(path);
    command.args(["/S", "/ACTUALIZAR"]);
    if let Some(folder) = std::env::current_exe()
        .ok()
        .as_deref()
        .and_then(Path::parent)
    {
        // NSIS lo quiere al final y sin comillas, aunque tenga espacios.
        command.raw_arg(format!("/D={}", folder.display()));
    }
    command.spawn().is_ok()
}

fn download(
    address: &str,
    seconds: u64,
    limit: u64,
    mut progress: impl FnMut(u64),
) -> Result<Vec<u8>, Failure> {
    let agent = lrclib::agent(
        Duration::from_secs(seconds),
        address.starts_with("https://"),
    );
    let mut response = agent.get(address).call().map_err(|_| Failure::Network)?;
    let mut reader = response.body_mut().as_reader().take(limit + 1);
    let (mut bytes, mut piece) = (Vec::new(), vec![0; 32 * 1024]);
    loop {
        match reader.read(&mut piece) {
            Ok(0) => break,
            Ok(n) => bytes.extend_from_slice(&piece[..n]),
            Err(_) => return Err(Failure::Network),
        }
        progress(bytes.len() as u64);
    }
    if bytes.len() as u64 > limit {
        return Err(Failure::NotGenuine);
    }
    Ok(bytes)
}

fn sha256(bytes: &[u8]) -> Option<[u8; 32]> {
    let mut hash = [0; 32];
    unsafe { BCryptHash(BCRYPT_SHA256_ALG_HANDLE, None, bytes, &mut hash) }
        .is_ok()
        .then_some(hash)
}

/// Comprueba la firma con el cifrado de Windows. Cualquier fallo cuenta como falsa.
fn genuine(manifest: &Manifest, public_key: &str) -> bool {
    let (Some(point), Some(signature), Some(hash)) = (
        from_hex(public_key).filter(|p| p.len() == 64),
        from_hex(&manifest.signature),
        sha256(manifest.signed_text().as_bytes()),
    ) else {
        return false;
    };
    // BCRYPT_ECCKEY_BLOB: «ECS1», los bytes de cada coordenada y las dos coordenadas.
    let mut blob = b"ECS1".to_vec();
    blob.extend_from_slice(&32_u32.to_le_bytes());
    blob.extend_from_slice(&point);
    unsafe {
        let mut key = BCRYPT_KEY_HANDLE::default();
        let imported = BCryptImportKeyPair(
            BCRYPT_ECDSA_P256_ALG_HANDLE,
            None,
            BCRYPT_ECCPUBLIC_BLOB,
            &mut key,
            &blob,
            0,
        );
        if imported.is_err() {
            return false;
        }
        let good = BCryptVerifySignature(key, None, &hash, &signature, BCRYPT_FLAGS(0)).is_ok();
        let _ = BCryptDestroyKey(key);
        good
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Firmado con la clave de verdad para una versión que no existe.
    const SAMPLE: &str = r#"{"version":"0.0.1","size":16,"sha256":"a017db94f74dcc277720e0df956185d92ecc0d811587a3f4680a28aff23cdf04","signature":"10b5cf931c3711c5105124d9aa054d18b39855bc6a2f2e054001f85460e843919e9b5223ace21ca0bbdf06e1eea49ee03cbec49af2b4bcba7f23b2f6a260ac9b"}"#;

    #[test]
    fn the_real_key_signs_and_nothing_else_passes() {
        let good = Manifest::parse(SAMPLE.as_bytes()).unwrap();
        assert!(genuine(&good, PUBLIC_KEY));
        let change = |f: fn(&mut Manifest)| {
            let mut m = good.clone();
            f(&mut m);
            genuine(&m, PUBLIC_KEY)
        };
        assert!(!change(|m| m.version = "9.9.9".into()));
        assert!(!change(|m| m.size += 1));
        assert!(!change(|m| m.sha256 = "00".repeat(32)));
        assert!(!change(|m| m.signature = "00".repeat(64)));
        assert!(!genuine(&good, &"00".repeat(64)));
        assert!(!genuine(&good, ""));
    }

    #[test]
    fn hashes_like_everyone_else() {
        assert_eq!(
            to_hex(&sha256(b"abc").unwrap()),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }
}

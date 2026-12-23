//! Consultas a LRCLIB en un hilo aparte. Solo salen título, artista, álbum y duración.

use crate::{system, Event};
use croon_core::lyrics::{self, Lyrics, Query, Track};
use rusqlite::Connection;
use std::{
    path::PathBuf,
    sync::mpsc::{channel, Sender},
    time::Duration,
};
use tao::event_loop::EventLoopProxy;
use ureq::{
    tls::{RootCerts, TlsConfig, TlsProvider},
    Agent,
};

const SERVER: &str = "https://lrclib.net/api";
const PATIENCE: Duration = Duration::from_secs(10);

pub fn start(database: PathBuf, proxy: EventLoopProxy<Event>) -> Sender<Query> {
    let (sender, receiver) = channel::<Query>();
    std::thread::spawn(move || {
        let agent = agent(PATIENCE, true);
        let cache = open_cache(&database);
        while let Ok(mut query) = receiver.recv() {
            // Al cambiar de canción llegan varios estados seguidos: vale el último.
            std::thread::sleep(Duration::from_millis(300));
            if let Some(newer) = receiver.try_iter().last() {
                query = newer;
            }
            let lyrics = lookup(&agent, cache.as_ref(), &query);
            let event = Event::Lyrics {
                key: query.key(),
                video_id: query.video_id,
                lyrics,
            };
            if proxy.send_event(event).is_err() {
                return;
            }
        }
    });
    sender
}

/// `only_https`: solo las pruebas de actualización locales lo apagan.
pub fn agent(timeout: Duration, only_https: bool) -> Agent {
    Agent::config_builder()
        .timeout_global(Some(timeout))
        .user_agent(concat!("croon/", env!("CARGO_PKG_VERSION")))
        .https_only(only_https)
        .tls_config(
            TlsConfig::builder()
                .provider(TlsProvider::NativeTls)
                .root_certs(RootCerts::PlatformVerifier)
                .build(),
        )
        .build()
        .into()
}

fn open_cache(path: &PathBuf) -> Option<Connection> {
    let db = Connection::open(path).ok()?;
    db.busy_timeout(Duration::from_secs(2)).ok()?;
    lyrics::create_table(&db).ok()?;
    Some(db)
}

fn lookup(agent: &Agent, cache: Option<&Connection>, query: &Query) -> Lyrics {
    let key = query.key();
    if let Some(found) = cache.and_then(|db| lyrics::cached(db, &key, system::now()).ok()?) {
        return found;
    }
    match fetch(agent, query) {
        Ok(track) => {
            if let Some(db) = cache {
                if lyrics::store(db, &key, track.as_ref(), system::now()).is_err() {
                    system::log("no se pudo guardar la letra");
                }
            }
            track.as_ref().map_or(Lyrics::None, lyrics::to_lyrics)
        }
        Err(kind) => {
            system::log(&format!("LRCLIB no responde: {kind}"));
            Lyrics::Error
        }
    }
}

/// El error es solo una categoría: el original podría incluir la dirección con la búsqueda.
fn fetch(agent: &Agent, query: &Query) -> Result<Option<Track>, &'static str> {
    let mut request = agent
        .get(format!("{SERVER}/get"))
        .query("track_name", &query.title)
        .query("artist_name", &query.artist)
        .query("duration", format!("{:.0}", query.duration));
    if let Some(album) = &query.album {
        request = request.query("album_name", album);
    }
    match request.call() {
        Ok(mut response) => {
            let track: Option<Track> = response.body_mut().read_json().ok();
            if let Some(track) = track.filter(|t| lyrics::accepts(query, t)) {
                return Ok(Some(track));
            }
        }
        Err(ureq::Error::StatusCode(400 | 404)) => {}
        Err(error) => return Err(category(&error)),
    }
    let tracks: Vec<Track> = agent
        .get(format!("{SERVER}/search"))
        .query("track_name", &query.title)
        .query("artist_name", &query.artist)
        .call()
        .and_then(|mut response| response.body_mut().read_json())
        .map_err(|error| category(&error))?;
    Ok(lyrics::choose(query, &tracks).cloned())
}

fn category(error: &ureq::Error) -> &'static str {
    match error {
        ureq::Error::Timeout(_) => "tiempo agotado",
        ureq::Error::StatusCode(_) => "respuesta de error",
        ureq::Error::Json(_) => "respuesta ilegible",
        _ => "sin conexión",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Usa la red real: cargo test -p croon-app -- --ignored
    #[test]
    #[ignore = "necesita internet"]
    fn real_server_answers() {
        let query = |title: &str| Query {
            video_id: "prueba".into(),
            title: title.into(),
            artist: "Queen".into(),
            album: None,
            duration: 354.0,
        };
        let found = lookup(&agent(PATIENCE, true), None, &query("Bohemian Rhapsody"));
        assert!(matches!(found, Lyrics::Synced(..) | Lyrics::Plain(_)));
        assert_eq!(
            lookup(&agent(PATIENCE, true), None, &query("zzqx no existe 98431")),
            Lyrics::None
        );
    }
}

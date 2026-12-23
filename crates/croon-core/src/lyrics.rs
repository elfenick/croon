//! Coincidencia con LRCLIB y caché local de letras.

use crate::lrc;
use rusqlite::{params, Connection, OptionalExtension};
use serde::Deserialize;
use unicode_normalization::{char::is_combining_mark, UnicodeNormalization};

/// Diferencia máxima de duración, en segundos.
pub const TOLERANCE: f64 = 2.0;
/// Cuánto se recuerda que una canción no tiene letra.
pub const NEGATIVE_TTL: i64 = 7 * 24 * 3600;

#[derive(Debug, Clone, PartialEq)]
pub enum Lyrics {
    /// Líneas con tiempo y la misma letra como texto.
    Synced(Vec<(f64, String)>, String),
    Plain(String),
    None,
    Error,
}

/// Lo único que se envía a LRCLIB, más el identificador local.
#[derive(Debug, Clone, PartialEq)]
pub struct Query {
    pub video_id: String,
    pub title: String,
    pub artist: String,
    pub album: Option<String>,
    pub duration: f64,
}

impl Query {
    /// Clave de caché: si cambian título, artista o duración no se reutiliza la respuesta anterior.
    pub fn key(&self) -> String {
        format!(
            "{}|{}|{}|{:.0}",
            self.video_id,
            normalize(&self.title),
            normalize(&self.artist),
            self.duration
        )
    }
}

/// Al cambiar de canción la duración puede ser aún la anterior: se busca cuando los datos
/// llevan un momento sin cambiar.
#[derive(Debug, Default)]
pub struct Settler {
    key: String,
    waiting: Option<(Query, f64)>,
}

impl Settler {
    pub const WAIT: f64 = 1.5;

    /// La canción de la que se espera o se tiene respuesta.
    pub fn key(&self) -> &str {
        &self.key
    }

    /// True si es otra canción o han cambiado sus datos. `clock` es un reloj monótono en segundos.
    pub fn see(&mut self, query: Query, clock: f64) -> bool {
        let key = query.key();
        let new = key != self.key;
        if new {
            self.key = key;
            self.waiting = Some((query, clock + Self::WAIT));
        }
        new
    }

    /// Cuándo hay que volver a llamar a `ready`.
    pub fn due(&self) -> Option<f64> {
        self.waiting.as_ref().map(|w| w.1)
    }

    pub fn ready(&mut self, clock: f64) -> Option<Query> {
        self.waiting.take_if(|w| w.1 <= clock).map(|w| w.0)
    }
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Track {
    pub track_name: Option<String>,
    pub artist_name: Option<String>,
    pub duration: Option<f64>,
    pub plain_lyrics: Option<String>,
    pub synced_lyrics: Option<String>,
}

/// Minúsculas, sin acentos, sin signos y sin añadidos como "(Official Video)".
pub fn normalize(text: &str) -> String {
    fold(&without_noise(text))
}

/// Minúsculas, sin acentos y sin signos.
pub fn fold(text: &str) -> String {
    let mut out = String::new();
    for c in text.nfkd().filter(|c| !is_combining_mark(*c)) {
        if c.is_alphanumeric() {
            out.extend(c.to_lowercase());
        } else if !matches!(c, '\'' | '’' | '`') && !out.ends_with(' ') {
            out.push(' ');
        }
    }
    out.trim().to_owned()
}

/// Quita solo los paréntesis que no distinguen una versión de otra.
fn without_noise(text: &str) -> String {
    const STARTS: [&str; 5] = ["feat", "ft.", "ft ", "con ", "with "];
    const CONTAINS: [&str; 7] = [
        "official",
        "oficial",
        "lyric",
        "letra",
        "remaster",
        "visualizer",
        "audio",
    ];
    let mut out = String::new();
    let mut rest = text;
    while let Some(open) = rest.find(['(', '[']) {
        let close = if rest[open..].starts_with('(') {
            ')'
        } else {
            ']'
        };
        let Some(len) = rest[open..].find(close) else {
            break;
        };
        let inner = rest[open + 1..open + len].to_lowercase();
        out.push_str(&rest[..open]);
        let noise = STARTS.iter().any(|s| inner.starts_with(s))
            || CONTAINS.iter().any(|s| inner.contains(s));
        if !noise {
            out.push_str(&rest[open..=open + len]);
        }
        rest = &rest[open + len + 1..];
    }
    out + rest
}

/// El primer artista de "A, B y C" o "A feat. B".
fn main_artist(artist: &str) -> String {
    let lower = artist.to_lowercase();
    let cut = [
        ",", " & ", " feat", " ft.", " ft ", " x ", ";", " y ", " • ",
    ]
    .iter()
    .filter_map(|s| lower.find(s))
    .filter(|&i| i > 0 && artist.is_char_boundary(i))
    .min()
    .unwrap_or(artist.len());
    normalize(&artist[..cut])
}

fn same_artist(a: &str, b: &str) -> bool {
    let (x, y) = (normalize(a), normalize(b));
    if x.is_empty() || y.is_empty() {
        return false;
    }
    x == y || main_artist(a) == main_artist(b)
}

/// Artista y título iguales una vez normalizados, y duración a 2 segundos como mucho.
pub fn accepts(query: &Query, track: &Track) -> bool {
    let (Some(title), Some(artist), Some(duration)) =
        (&track.track_name, &track.artist_name, track.duration)
    else {
        return false;
    };
    let wanted = normalize(&query.title);
    !wanted.is_empty()
        && wanted == normalize(title)
        && same_artist(&query.artist, artist)
        && (query.duration - duration).abs() <= TOLERANCE
}

/// El mejor resultado aceptable: primero con tiempos, luego por duración más cercana.
pub fn choose<'a>(query: &Query, tracks: &'a [Track]) -> Option<&'a Track> {
    let score = |t: &Track| {
        let kind = match to_lyrics(t) {
            Lyrics::Synced(..) => 0,
            Lyrics::Plain(_) => 1,
            _ => 2,
        };
        (kind, (query.duration - t.duration.unwrap_or(0.0)).abs())
    };
    tracks.iter().filter(|t| accepts(query, t)).min_by(|a, b| {
        let (a, b) = (score(a), score(b));
        a.0.cmp(&b.0).then(a.1.total_cmp(&b.1))
    })
}

pub fn to_lyrics(track: &Track) -> Lyrics {
    let plain = track.plain_lyrics.as_deref().unwrap_or("").trim();
    build(track.synced_lyrics.as_deref().unwrap_or(""), plain)
}

fn build(synced: &str, plain: &str) -> Lyrics {
    let lines = lrc::parse(synced);
    if lines.iter().any(|l| !l.1.is_empty()) {
        let text = if plain.is_empty() {
            lines
                .iter()
                .map(|l| l.1.as_str())
                .collect::<Vec<_>>()
                .join("\n")
        } else {
            plain.to_owned()
        };
        Lyrics::Synced(lines, text)
    } else if plain.is_empty() {
        Lyrics::None
    } else {
        Lyrics::Plain(plain.to_owned())
    }
}

pub fn create_table(db: &Connection) -> rusqlite::Result<()> {
    db.execute_batch(
        "CREATE TABLE IF NOT EXISTS lyrics (
            key TEXT PRIMARY KEY, synced TEXT NOT NULL, plain TEXT NOT NULL, fetched_at INTEGER NOT NULL
        ) WITHOUT ROWID;",
    )
}

pub fn cached(db: &Connection, key: &str, now: i64) -> rusqlite::Result<Option<Lyrics>> {
    let row: Option<(String, String, i64)> = db
        .query_row(
            "SELECT synced, plain, fetched_at FROM lyrics WHERE key = ?1",
            [key],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .optional()?;
    Ok(
        row.and_then(|(synced, plain, at)| match build(&synced, &plain) {
            Lyrics::None if now - at >= NEGATIVE_TTL => None,
            lyrics => Some(lyrics),
        }),
    )
}

/// Guarda también que no hay letra (track None). Los errores no se guardan.
pub fn store(db: &Connection, key: &str, track: Option<&Track>, now: i64) -> rusqlite::Result<()> {
    let field = |f: fn(&Track) -> &Option<String>| {
        track
            .and_then(|t| f(t).as_deref())
            .unwrap_or("")
            .trim()
            .to_owned()
    };
    db.execute(
        "INSERT OR REPLACE INTO lyrics (key, synced, plain, fetched_at) VALUES (?1, ?2, ?3, ?4)",
        params![
            key,
            field(|t| &t.synced_lyrics),
            field(|t| &t.plain_lyrics),
            now
        ],
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn q(title: &str, artist: &str, duration: f64) -> Query {
        Query {
            video_id: "v".into(),
            title: title.into(),
            artist: artist.into(),
            album: None,
            duration,
        }
    }

    fn t(title: &str, artist: &str, duration: f64) -> Track {
        Track {
            track_name: Some(title.into()),
            artist_name: Some(artist.into()),
            duration: Some(duration),
            ..Default::default()
        }
    }

    #[test]
    fn normalises_accents_case_and_noise() {
        assert_eq!(normalize("  Canción  de PRUEBA!! "), "cancion de prueba");
        assert_eq!(normalize("Tema (Official Video)"), "tema");
        assert_eq!(normalize("Tema [feat. Otro]"), "tema");
        assert_eq!(normalize("Don't Stop"), normalize("Don’t stop"));
        assert_ne!(normalize("Tema (Live)"), normalize("Tema"));
        assert_ne!(normalize("Tema (Remix)"), normalize("Tema"));
    }

    #[test]
    fn duration_limit_is_two_seconds() {
        assert!(accepts(&q("Tema", "Ana", 200.0), &t("tema", "ANA", 202.0)));
        assert!(accepts(&q("Tema", "Ana", 200.0), &t("tema", "ANA", 198.0)));
        assert!(!accepts(&q("Tema", "Ana", 200.0), &t("tema", "ANA", 202.1)));
    }

    #[test]
    fn artist_and_title_must_match() {
        assert!(accepts(
            &q("Tema", "Ana, Luis y Eva", 200.0),
            &t("Tema", "Ana", 200.0)
        ));
        assert!(!accepts(
            &q("Tema", "Ana", 200.0),
            &t("Tema", "Luis", 200.0)
        ));
        assert!(!accepts(&q("Tema", "Ana", 200.0), &t("Otro", "Ana", 200.0)));
        assert!(!accepts(
            &q("Tema", "Ana", 200.0),
            &t("Tema (Live)", "Ana", 200.0)
        ));
        assert!(!accepts(&q("", "", 200.0), &t("", "", 200.0)));
        assert!(!accepts(&q("Tema", "Ana", 200.0), &Track::default()));
    }

    #[test]
    fn prefers_synced_then_closest() {
        let plain = Track {
            plain_lyrics: Some("a".into()),
            ..t("Tema", "Ana", 200.0)
        };
        let far = Track {
            synced_lyrics: Some("[00:01.00]a".into()),
            ..t("Tema", "Ana", 201.9)
        };
        let near = Track {
            synced_lyrics: Some("[00:01.00]b".into()),
            ..t("Tema", "Ana", 200.5)
        };
        let wrong = Track {
            synced_lyrics: Some("[00:01.00]c".into()),
            ..t("Tema", "Luis", 200.0)
        };
        let all = [plain, far, near, wrong];
        assert_eq!(
            choose(&q("Tema", "Ana", 200.0), &all).unwrap().duration,
            Some(200.5)
        );
        assert!(choose(&q("Nada", "Ana", 200.0), &all).is_none());
    }

    #[test]
    fn cache_keeps_negatives_for_a_while() {
        let db = Connection::open_in_memory().unwrap();
        create_table(&db).unwrap();
        let key = q("Tema", "Ana", 1.0).key();
        assert_eq!(cached(&db, &key, 0).unwrap(), None);
        store(&db, &key, None, 1000).unwrap();
        assert_eq!(cached(&db, &key, 1001).unwrap(), Some(Lyrics::None));
        assert_eq!(cached(&db, &key, 1000 + NEGATIVE_TTL).unwrap(), None);
        let track = Track {
            synced_lyrics: Some("[00:01.00]a".into()),
            ..Default::default()
        };
        store(&db, &key, Some(&track), 1000).unwrap();
        assert!(matches!(
            cached(&db, &key, i64::MAX).unwrap(),
            Some(Lyrics::Synced(..))
        ));
    }

    #[test]
    fn a_changed_title_has_another_key() {
        assert_ne!(q("Uno", "Ana", 1.0).key(), q("Dos", "Ana", 1.0).key());
    }

    #[test]
    fn a_stale_duration_is_never_looked_up() {
        assert_ne!(q("T", "A", 100.0).key(), q("T", "A", 200.0).key());
        assert_eq!(q("T", "A", 200.1).key(), q("T", "A", 200.4).key());
        let mut s = Settler::default();
        assert!(s.see(q("T", "A", 100.0), 0.0));
        assert!(s.see(q("T", "A", 200.0), 1.0));
        assert_eq!(s.ready(1.6), None);
        assert!(!s.see(q("T", "A", 200.2), 2.0));
        assert_eq!(s.due(), Some(2.5));
        assert_eq!(s.ready(2.5).unwrap().duration, 200.0);
        assert_eq!((s.ready(9.0), s.due()), (None, None));
        assert!(!s.see(q("T", "A", 200.0), 10.0));
    }
}

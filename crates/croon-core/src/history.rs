//! Historial local. Una reproducción cuenta una vez, al sonar 30 segundos.

use crate::{lyrics, messages::PlayerState};
use rusqlite::{params, Connection};
use serde::Serialize;

pub const COUNT_AFTER: f64 = 30.0;
pub const MAX_ITEMS: usize = 500;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryItem {
    pub video_id: String,
    pub title: String,
    pub artist: String,
    pub art_url: String,
    /// Segundos desde 1970.
    pub played_at: i64,
    /// Cuántas veces ha sonado. En la lista de recientes, siempre 1.
    pub plays: u32,
}

/// Suma el tiempo que de verdad ha sonado: ni saltos, ni pausas, ni anuncios.
#[derive(Debug, Default)]
pub struct PlayCounter {
    video_id: String,
    position: f64,
    clock: f64,
    heard: f64,
    counted: bool,
    running: bool,
}

impl PlayCounter {
    /// `clock` es un reloj monótono en segundos. Devuelve true cuando toca apuntarla.
    pub fn update(&mut self, state: &PlayerState, clock: f64) -> bool {
        if state.ad != Some(false) || state.video_id.is_empty() {
            self.running = false;
            return false;
        }
        let looped =
            state.position < 5.0 && state.duration > 10.0 && self.position > state.duration - 5.0;
        if state.video_id != self.video_id || looped {
            *self = Self {
                video_id: state.video_id.clone(),
                ..Self::default()
            };
        } else if self.running {
            let moved = state.position - self.position;
            let elapsed = clock - self.clock;
            if moved > 0.0 && moved <= elapsed * 2.0 + 1.0 {
                self.heard += moved;
            }
        }
        self.position = state.position;
        self.clock = clock;
        self.running = state.playing;
        let count = !self.counted && self.heard >= COUNT_AFTER;
        self.counted |= count;
        count
    }
}

pub fn create_table(db: &Connection) -> rusqlite::Result<()> {
    db.execute_batch(
        "CREATE TABLE IF NOT EXISTS plays (
            id INTEGER PRIMARY KEY, video_id TEXT NOT NULL, title TEXT NOT NULL,
            artist TEXT NOT NULL, art_url TEXT NOT NULL, played_at INTEGER NOT NULL
        );
        CREATE TABLE IF NOT EXISTS last (
            id INTEGER PRIMARY KEY, video_id TEXT NOT NULL, title TEXT NOT NULL, artist TEXT NOT NULL,
            art_url TEXT NOT NULL, position REAL NOT NULL, list TEXT NOT NULL
        );",
    )
}

pub fn add(db: &Connection, state: &PlayerState, now: i64) -> rusqlite::Result<()> {
    db.execute(
        "INSERT INTO plays (video_id, title, artist, art_url, played_at) VALUES (?1, ?2, ?3, ?4, ?5)",
        params![state.video_id, state.title, state.artist, state.art_url, now],
    )?;
    Ok(())
}

/// En qué orden se enseña el historial.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Order {
    /// Las más recientes primero.
    #[default]
    Recent,
    /// Las más escuchadas de los últimos treinta días.
    Month,
    /// Las más escuchadas desde siempre.
    Ever,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Query {
    pub text: String,
    pub order: Order,
}

/// Lo que coincide con la búsqueda, sin distinguir acentos ni mayúsculas. Como mucho `MAX_ITEMS`.
pub fn find(db: &Connection, query: &Query, now: i64) -> rusqlite::Result<Vec<HistoryItem>> {
    let sql = match query.order {
        Order::Recent => {
            "SELECT video_id, title, artist, art_url, played_at, 1 FROM plays
             WHERE played_at >= ?1 ORDER BY id DESC"
        }
        // Con MAX, SQLite toma el resto de la fila más reciente.
        Order::Month | Order::Ever => {
            "SELECT video_id, title, artist, art_url, MAX(played_at), COUNT(*) FROM plays
             WHERE played_at >= ?1 GROUP BY video_id ORDER BY COUNT(*) DESC, MAX(played_at) DESC"
        }
    };
    let since = if query.order == Order::Month {
        now - 30 * 24 * 60 * 60
    } else {
        i64::MIN
    };
    let wanted = lyrics::fold(&query.text);
    let words: Vec<&str> = wanted.split_whitespace().collect();
    let mut found = Vec::new();
    let mut statement = db.prepare(sql)?;
    let mut rows = statement.query([since])?;
    while let Some(r) = rows.next()? {
        let item = HistoryItem {
            video_id: r.get(0)?,
            title: r.get(1)?,
            artist: r.get(2)?,
            art_url: r.get(3)?,
            played_at: r.get(4)?,
            plays: r.get(5)?,
        };
        if !words.is_empty() {
            let text = lyrics::fold(&format!("{} {}", item.title, item.artist));
            if !words.iter().all(|word| text.contains(word)) {
                continue;
            }
        }
        found.push(item);
        if found.len() == MAX_ITEMS {
            break;
        }
    }
    Ok(found)
}

/// La última canción y dónde se quedó, para retomarla al volver a abrir Croon.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Last {
    pub video_id: String,
    pub title: String,
    pub artist: String,
    pub art_url: String,
    pub position: f64,
    /// La lista desde la que sonaba.
    #[serde(skip)]
    pub list: String,
}

impl Last {
    /// None si no hay canción, o si puede ser un anuncio.
    pub fn of(state: &PlayerState) -> Option<Self> {
        let song = state.ad == Some(false) && state.duration > 0.0 && is_id(&state.video_id);
        song.then(|| Self {
            video_id: state.video_id.clone(),
            title: state.title.clone(),
            artist: state.artist.clone(),
            art_url: state.art_url.clone(),
            // Casi terminada: se empieza de nuevo.
            position: if state.position > state.duration - 10.0 {
                0.0
            } else {
                state.position.floor()
            },
            list: Some(state.list.clone())
                .filter(|l| is_id(l))
                .unwrap_or_default(),
        })
    }

    /// Sin lista conocida, sigue con la mezcla que YouTube Music hace de esa canción.
    pub fn path(&self) -> String {
        let id = &self.video_id;
        if self.list.is_empty() {
            format!("/watch?v={id}&list=RDAMVM{id}")
        } else {
            format!("/watch?v={id}&list={}", self.list)
        }
    }
}

fn is_id(text: &str) -> bool {
    (5..=100).contains(&text.len())
        && text
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

pub fn save_last(db: &Connection, last: &Last) -> rusqlite::Result<()> {
    db.execute(
        "INSERT OR REPLACE INTO last (id, video_id, title, artist, art_url, position, list)
         VALUES (1, ?1, ?2, ?3, ?4, ?5, ?6)",
        params![
            last.video_id,
            last.title,
            last.artist,
            last.art_url,
            last.position,
            last.list
        ],
    )?;
    Ok(())
}

pub fn last(db: &Connection) -> Option<Last> {
    db.query_row(
        "SELECT video_id, title, artist, art_url, position, list FROM last WHERE id = 1",
        [],
        |r| {
            Ok(Last {
                video_id: r.get(0)?,
                title: r.get(1)?,
                artist: r.get(2)?,
                art_url: r.get(3)?,
                position: r.get(4)?,
                list: r.get(5)?,
            })
        },
    )
    .ok()
}

/// Borra también las letras guardadas y la última canción, que dicen qué se ha escuchado, y no deja restos en el archivo.
pub fn clear(db: &Connection) -> rusqlite::Result<()> {
    lyrics::create_table(db)?;
    db.execute_batch("BEGIN; DELETE FROM plays; DELETE FROM last; DELETE FROM lyrics; COMMIT;")?;
    db.execute_batch("VACUUM;")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(id: &str, position: f64) -> PlayerState {
        PlayerState {
            video_id: id.into(),
            title: "T".into(),
            position,
            duration: 200.0,
            playing: true,
            ad: Some(false),
            ..Default::default()
        }
    }

    fn play(c: &mut PlayCounter, id: &str, from: u32, to: u32, clock: &mut f64) -> usize {
        (from..=to)
            .filter(|&p| {
                *clock += 1.0;
                c.update(&at(id, f64::from(p)), *clock)
            })
            .count()
    }

    #[test]
    fn counts_once_after_thirty_seconds() {
        let (mut c, mut k) = (PlayCounter::default(), 0.0);
        assert_eq!(play(&mut c, "a", 0, 29, &mut k), 0);
        assert_eq!(play(&mut c, "a", 30, 199, &mut k), 1);
        assert_eq!(
            play(&mut c, "a", 0, 40, &mut k),
            1,
            "repetir cuenta otra vez"
        );
        assert_eq!(play(&mut c, "b", 0, 40, &mut k), 1);
    }

    #[test]
    fn seeking_pausing_and_ads_do_not_count() {
        let mut c = PlayCounter::default();
        assert!(!c.update(&at("a", 0.0), 0.0));
        assert!(!c.update(&at("a", 100.0), 1.0));
        assert!(!c.update(&at("a", 101.0), 2.0));
        let paused = PlayerState {
            playing: false,
            ..at("b", 0.0)
        };
        for i in 0..100 {
            assert!(!c.update(&paused, f64::from(i)));
        }
        for ad in [Some(true), None] {
            for i in 0..100 {
                let ad = PlayerState {
                    ad,
                    ..at("c", f64::from(i))
                };
                assert!(!c.update(&ad, f64::from(i)));
            }
        }
    }

    #[test]
    fn stores_recent_first_and_clears() {
        let db = Connection::open_in_memory().unwrap();
        create_table(&db).unwrap();
        add(&db, &at("a", 0.0), 10).unwrap();
        add(&db, &at("b", 0.0), 20).unwrap();
        let items = find(&db, &Query::default(), 100).unwrap();
        assert_eq!(
            items
                .iter()
                .map(|i| i.video_id.as_str())
                .collect::<Vec<_>>(),
            ["b", "a"]
        );
        assert_eq!(serde_json::to_value(&items[0]).unwrap()["playedAt"], 20);
        clear(&db).unwrap();
        assert!(find(&db, &Query::default(), 100).unwrap().is_empty());
    }

    #[test]
    fn searches_and_ranks() {
        let db = Connection::open_in_memory().unwrap();
        create_table(&db).unwrap();
        let day = 24 * 60 * 60;
        let put = |id: &str, title: &str, artist: &str, day_number: i64| {
            let song = PlayerState {
                title: title.into(),
                artist: artist.into(),
                ..at(id, 0.0)
            };
            add(&db, &song, day_number * day).unwrap();
        };
        for d in [1, 2, 3] {
            put("vieja", "Canción añeja", "Ana", d);
        }
        for d in [98, 99] {
            put("nueva", "Otra", "José Pérez", d);
        }
        put("una", "Canción suelta (feat. Lola)", "José", 97);
        let ids = |text: &str, order| {
            let query = Query {
                text: text.into(),
                order,
            };
            find(&db, &query, 100 * day)
                .unwrap()
                .into_iter()
                .map(|i| (i.video_id, i.plays))
                .collect::<Vec<_>>()
        };
        let pair = |id: &str, n: u32| (id.to_owned(), n);
        assert_eq!(
            ids("", Order::Ever),
            [pair("vieja", 3), pair("nueva", 2), pair("una", 1)]
        );
        assert_eq!(ids("", Order::Month), [pair("nueva", 2), pair("una", 1)]);
        assert_eq!(ids("CANCION jose", Order::Recent), [pair("una", 1)]);
        assert_eq!(ids("perez", Order::Recent).len(), 2);
        assert_eq!(ids("lola", Order::Ever), [pair("una", 1)]);
        assert!(ids("%", Order::Recent).len() <= 6 && ids("nada de esto", Order::Ever).is_empty());
    }

    #[test]
    fn remembers_the_last_song_but_never_an_ad() {
        let db = Connection::open_in_memory().unwrap();
        create_table(&db).unwrap();
        assert_eq!(last(&db), None);
        let mut song = at("abcdefghijk", 63.8);
        song.list = "PLabc_123".into();
        let kept = Last::of(&song).unwrap();
        save_last(&db, &kept).unwrap();
        save_last(&db, &kept).unwrap();
        assert_eq!(last(&db), Some(kept.clone()));
        assert_eq!(
            (kept.position, kept.path().as_str()),
            (63.0, "/watch?v=abcdefghijk&list=PLabc_123")
        );
        song.list = "x&y=1".into();
        assert_eq!(
            Last::of(&song).unwrap().path(),
            "/watch?v=abcdefghijk&list=RDAMVMabcdefghijk"
        );
        song.position = 195.0;
        assert_eq!(Last::of(&song).unwrap().position, 0.0);
        for ad in [Some(true), None] {
            assert_eq!(Last::of(&PlayerState { ad, ..song.clone() }), None);
        }
        clear(&db).unwrap();
        assert_eq!(last(&db), None);
    }

    #[test]
    fn clearing_leaves_no_trace_in_the_file() {
        let path = std::env::temp_dir().join(format!("croon-rastro-{}.db", std::process::id()));
        let _ = std::fs::remove_file(&path);
        let db = Connection::open(&path).unwrap();
        create_table(&db).unwrap();
        lyrics::create_table(&db).unwrap();
        let song = PlayerState {
            title: "TITULOSECRETO".into(),
            ..at("a", 0.0)
        };
        add(&db, &song, 10).unwrap();
        let last_song = PlayerState {
            title: "ULTIMASECRETA".into(),
            ..at("abcdefghijk", 50.0)
        };
        save_last(&db, &Last::of(&last_song).unwrap()).unwrap();
        lyrics::store(&db, "CLAVESECRETA", None, 1).unwrap();
        clear(&db).unwrap();
        assert_eq!(lyrics::cached(&db, "CLAVESECRETA", 2).unwrap(), None);
        drop(db);
        let bytes = std::fs::read(&path).unwrap();
        let _ = std::fs::remove_file(&path);
        for secret in [&b"TITULOSECRETO"[..], b"CLAVESECRETA", b"ULTIMASECRETA"] {
            assert!(!bytes.windows(secret.len()).any(|w| w == secret));
        }
    }
}

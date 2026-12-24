//! Mensajes del contrato IPC. Lo desconocido o mal formado se ignora.

use crate::{history, settings::Settings, sleep};
use serde::Serialize;
use serde_json::{json, Map, Value};

const MAX_TEXT: usize = 1000;
const MAX_PATH: usize = 2048;
const MAX_DOWNLOADS: usize = 300;
const MAX_QUEUE: usize = 200;

/// Estado del reproductor tal como lo cuenta el puente.
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerState {
    /// Media real en kbps del formato que suena, según YouTube.
    pub bitrate: Option<f64>,
    pub video_id: String,
    pub title: String,
    pub artist: String,
    pub album: Option<String>,
    pub art_url: String,
    pub duration: f64,
    pub position: f64,
    pub playing: bool,
    pub volume: f64,
    pub muted: bool,
    pub liked: Option<bool>,
    pub disliked: Option<bool>,
    /// La cola y el vídeo están abiertos en la página.
    pub expanded: bool,
    /// La página lleva puesto el aspecto de Croon.
    pub dressed: bool,
    /// "off", "all" o "one".
    pub repeat: Option<String>,
    /// La reproducción aleatoria está activada.
    pub shuffle: Option<bool>,
    /// None: no se sabe, y entonces se trata como un anuncio.
    pub ad: Option<bool>,
    pub itag: Option<i64>,
    pub premium_formats: Option<bool>,
    pub signed_in: Option<bool>,
    /// Lo que dice la página de la suscripción de la cuenta.
    pub subscriber: Option<bool>,
    /// Huella de la cuenta: solo sirve para notar que ha cambiado. No se guarda ni sale de aquí.
    #[serde(skip)]
    pub account: String,
    pub is_video: Option<bool>,
    pub path: String,
    /// La descarga de esta canción. None: no se sabe, o la cuenta no puede descargar.
    pub download: Option<SongDownload>,
    /// La lista desde la que suena. Solo sirve para retomarla.
    #[serde(skip)]
    pub list: String,
}

/// Cómo está la descarga de la canción que suena.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SongDownload {
    /// "none", "unavailable", "waiting", "active", "paused", "failed" o "done".
    pub state: String,
    pub progress: f64,
    /// Vino con una lista o un álbum: no se puede quitar sola.
    pub in_list: bool,
}

impl SongDownload {
    fn from_value(value: &Value) -> Option<Self> {
        let map = value.as_object()?;
        let state = text(map, "state");
        [
            "none",
            "unavailable",
            "waiting",
            "active",
            "paused",
            "failed",
            "done",
        ]
        .contains(&state.as_str())
        .then(|| Self {
            state,
            progress: number(map, "progress").unwrap_or(0.0).clamp(0.0, 1.0),
            in_list: boolean(map, "inList").unwrap_or(false),
        })
    }
}

/// Una canción que la página descarga o ha descargado.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Download {
    pub id: String,
    pub title: String,
    pub artist: String,
    /// "active", "waiting", "paused", "failed" o "done".
    pub state: String,
    pub progress: f64,
}

/// Lo que la página cuenta de sus descargas. `items` puede traer solo una parte.
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
pub struct Downloads {
    pub total: u64,
    pub done: u64,
    pub failed: u64,
    pub progress: f64,
    pub items: Vec<Download>,
}

impl Downloads {
    fn from_map(map: &Map<String, Value>) -> Self {
        let count = |key| map.get(key).and_then(Value::as_u64).unwrap_or(0);
        let share =
            |map: &Map<String, Value>| number(map, "progress").unwrap_or(0.0).clamp(0.0, 1.0);
        let item = |value: &Value| {
            let map = value.as_object()?;
            let state = text(map, "state");
            matches!(
                state.as_str(),
                "active" | "waiting" | "paused" | "failed" | "done"
            )
            .then(|| Download {
                id: text(map, "id"),
                title: text(map, "title"),
                artist: text(map, "artist"),
                state,
                progress: share(map),
            })
        };
        let items = map.get("items").and_then(Value::as_array);
        Self {
            total: count("total"),
            done: count("done"),
            failed: count("failed"),
            progress: share(map),
            items: items
                .map(|list| list.iter().filter_map(item).take(MAX_DOWNLOADS).collect())
                .unwrap_or_default(),
        }
    }
}

/// Una canción de la cola. `index` es su sitio en la cola entera de la página.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct QueueItem {
    pub index: u64,
    pub id: String,
    pub title: String,
    pub artist: String,
    /// Ya escrita por la página, por ejemplo "3:34".
    pub length: String,
    pub art_url: String,
}

/// La cola de la página, o el trozo que rodea a lo que suena si es muy larga.
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
pub struct Queue {
    /// Sitio de la canción que suena.
    pub current: Option<u64>,
    pub items: Vec<QueueItem>,
}

impl Queue {
    fn from_map(map: &Map<String, Value>) -> Self {
        let item = |value: &Value| {
            let map = value.as_object()?;
            Some(QueueItem {
                index: map.get("index")?.as_u64()?,
                id: Some(text(map, "id")).filter(|id| !id.is_empty())?,
                title: text(map, "title"),
                artist: text(map, "artist"),
                length: text(map, "length"),
                art_url: text(map, "artUrl"),
            })
        };
        let items = map.get("items").and_then(Value::as_array);
        Self {
            current: map.get("current").and_then(Value::as_u64),
            items: items
                .map(|list| list.iter().filter_map(item).take(MAX_QUEUE).collect())
                .unwrap_or_default(),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum BridgeMessage {
    /// La página empieza a abrirse; todavía no hay nada dibujado.
    Hello,
    State(Box<PlayerState>),
    Downloads(Downloads),
    Queue(Queue),
    /// Ctrl+K con el foco en la página.
    Search,
    /// «Ver» en el aviso de la página de que algo se descargó.
    ShowDownloads,
    Bridge {
        ok: bool,
        reason: String,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub enum Command {
    Toggle,
    Play,
    Pause,
    Next,
    Prev,
    Like,
    Dislike,
    /// Menú de la canción, menú de la cuenta, y cola con vídeo: los abre la propia página.
    /// `at`: dónde está el botón de Croon, de 0 a 1 en el ancho de la página.
    Menu {
        at: Option<f64>,
    },
    Account,
    /// Cierra el menú abierto en la página, si hay alguno.
    CloseMenu,
    Expand,
    Shuffle,
    Repeat,
    Seek(f64),
    Volume(f64),
    Mute(bool),
    /// Descargar la canción que suena, o quitarla de las descargas. `id` confirma que sigue siendo ella.
    Download {
        on: bool,
        id: String,
    },
    /// La del temporizador: la página no la hace si justo entonces hay un anuncio.
    SleepPause,
    Open(String),
    /// Pasar a una canción de la cola. `id` confirma que sigue en ese sitio.
    Jump {
        index: u64,
        id: String,
    },
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LayoutRequest {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub visible: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum UiMessage {
    Ready,
    Cmd(Command),
    Layout(LayoutRequest),
    /// La interfaz espera una combinación nueva: los atajos no deben actuar.
    HotkeysListen(bool),
    /// Entrar o salir del modo mini.
    Mini(bool),
    /// Desplegar o recoger la cola del modo mini.
    Queue(bool),
    HistoryGet(history::Query),
    /// Seguir la última canción donde se quedó.
    Resume,
    Sleep(sleep::Request),
    HistoryClear,
    /// Buscar una versión nueva ahora, instalarla o ver qué cambia.
    UpdateCheck,
    UpdateInstall,
    UpdateNotes,
    SettingsSet(Settings),
    /// Volver a cargar YouTube Music. auto: lo pide la vuelta de la conexión, no una persona.
    PageOpen {
        auto: bool,
    },
}

fn object(raw: &str) -> Option<Map<String, Value>> {
    match serde_json::from_str(raw).ok()? {
        Value::Object(map) => Some(map),
        _ => None,
    }
}

fn text(map: &Map<String, Value>, key: &str) -> String {
    map.get(key)
        .and_then(Value::as_str)
        .map(|s| s.chars().take(MAX_TEXT).collect())
        .unwrap_or_default()
}

fn boolean(map: &Map<String, Value>, key: &str) -> Option<bool> {
    map.get(key).and_then(Value::as_bool)
}

fn number(map: &Map<String, Value>, key: &str) -> Option<f64> {
    map.get(key)
        .and_then(Value::as_f64)
        .filter(|n| n.is_finite())
}

fn seconds(map: &Map<String, Value>, key: &str) -> f64 {
    number(map, key).unwrap_or(0.0).max(0.0)
}

impl PlayerState {
    fn from_map(map: &Map<String, Value>) -> Option<Self> {
        // Un estado que no dice nada del anuncio no es del puente.
        let ad = map.get("ad")?.as_bool();
        Some(Self {
            bitrate: number(map, "bitrate").filter(|n| *n > 0.0 && *n < 10_000.0),
            video_id: text(map, "videoId"),
            title: text(map, "title"),
            artist: text(map, "artist"),
            album: Some(text(map, "album")).filter(|s| !s.is_empty()),
            art_url: text(map, "artUrl"),
            duration: seconds(map, "duration"),
            position: seconds(map, "position"),
            playing: boolean(map, "playing").unwrap_or(false),
            volume: number(map, "volume").unwrap_or(0.0).clamp(0.0, 100.0),
            muted: boolean(map, "muted").unwrap_or(false),
            liked: boolean(map, "liked"),
            disliked: boolean(map, "disliked"),
            expanded: boolean(map, "expanded").unwrap_or(false),
            dressed: boolean(map, "dressed").unwrap_or(false),
            repeat: Some(text(map, "repeat"))
                .filter(|r| matches!(r.as_str(), "off" | "all" | "one")),
            shuffle: boolean(map, "shuffle"),
            ad,
            itag: map.get("itag").and_then(Value::as_i64),
            premium_formats: boolean(map, "premiumFormats"),
            signed_in: boolean(map, "signedIn"),
            subscriber: boolean(map, "subscriber"),
            account: text(map, "account"),
            is_video: boolean(map, "isVideo"),
            download: map.get("download").and_then(SongDownload::from_value),
            path: text(map, "path"),
            list: text(map, "list"),
        })
    }
}

impl BridgeMessage {
    pub fn parse(raw: &str) -> Option<Self> {
        let map = object(raw)?;
        match map.get("type")?.as_str()? {
            "state" => PlayerState::from_map(&map).map(|s| Self::State(Box::new(s))),
            "hello" => Some(Self::Hello),
            "search" => Some(Self::Search),
            "showDownloads" => Some(Self::ShowDownloads),
            "downloads" => Some(Self::Downloads(Downloads::from_map(&map))),
            "queue" => Some(Self::Queue(Queue::from_map(&map))),
            "bridge" => Some(Self::Bridge {
                ok: boolean(&map, "ok")?,
                reason: text(&map, "reason"),
            }),
            _ => None,
        }
    }
}

impl Command {
    fn from_map(map: &Map<String, Value>) -> Option<Self> {
        Some(match map.get("cmd")?.as_str()? {
            "toggle" => Self::Toggle,
            "play" => Self::Play,
            "pause" => Self::Pause,
            "next" => Self::Next,
            "prev" => Self::Prev,
            "like" => Self::Like,
            "dislike" => Self::Dislike,
            "menu" => Self::Menu {
                at: number(map, "at").map(|at| at.clamp(0.0, 1.0)),
            },
            "closeMenu" => Self::CloseMenu,
            "account" => Self::Account,
            "expand" => Self::Expand,
            "shuffle" => Self::Shuffle,
            "repeat" => Self::Repeat,
            "seek" => Self::Seek(number(map, "position")?.max(0.0)),
            "volume" => Self::Volume(number(map, "value")?.clamp(0.0, 100.0)),
            "mute" => Self::Mute(boolean(map, "on")?),
            "download" => Self::Download {
                on: boolean(map, "on")?,
                id: Some(text(map, "id")).filter(|id| !id.is_empty())?,
            },
            "open" => Self::Open(valid_path(map.get("path")?.as_str()?)?.to_owned()),
            "jump" => Self::Jump {
                index: map.get("index")?.as_u64()?,
                id: Some(text(map, "id")).filter(|id| !id.is_empty())?,
            },
            _ => return None,
        })
    }

    /// El objeto que recibe window.__croon.cmd.
    pub fn to_json(&self) -> Value {
        match self {
            Self::Toggle => json!({"cmd": "toggle"}),
            Self::SleepPause => json!({"cmd": "pause", "unlessAd": true}),
            Self::Mute(on) => json!({"cmd": "mute", "on": on}),
            Self::Download { on, id } => json!({"cmd": "download", "on": on, "id": id}),
            Self::Play => json!({"cmd": "play"}),
            Self::Pause => json!({"cmd": "pause"}),
            Self::Next => json!({"cmd": "next"}),
            Self::Prev => json!({"cmd": "prev"}),
            Self::Like => json!({"cmd": "like"}),
            Self::Dislike => json!({"cmd": "dislike"}),
            Self::Menu { at } => json!({"cmd": "menu", "at": at}),
            Self::CloseMenu => json!({"cmd": "closeMenu"}),
            Self::Account => json!({"cmd": "account"}),
            Self::Expand => json!({"cmd": "expand"}),
            Self::Shuffle => json!({"cmd": "shuffle"}),
            Self::Repeat => json!({"cmd": "repeat"}),
            Self::Seek(position) => json!({"cmd": "seek", "position": position}),
            Self::Volume(value) => json!({"cmd": "volume", "value": value}),
            Self::Open(path) => json!({"cmd": "open", "path": path}),
            Self::Jump { index, id } => json!({"cmd": "jump", "index": index, "id": id}),
        }
    }
}

/// Una ruta interna: empieza por una sola barra y no puede apuntar a otro sitio.
fn valid_path(path: &str) -> Option<&str> {
    let ok = path.starts_with('/')
        && !path.starts_with("//")
        && path.len() <= MAX_PATH
        && !path.contains('\\')
        && !path.chars().any(char::is_control);
    ok.then_some(path)
}

impl UiMessage {
    pub fn parse(raw: &str) -> Option<Self> {
        let map = object(raw)?;
        match map.get("type")?.as_str()? {
            "ready" => Some(Self::Ready),
            "cmd" => Command::from_map(&map).map(Self::Cmd),
            "layout" => Some(Self::Layout(LayoutRequest {
                x: number(&map, "x")?,
                y: number(&map, "y")?,
                w: number(&map, "w")?,
                h: number(&map, "h")?,
                visible: boolean(&map, "visible")?,
            })),
            "page.open" => Some(Self::PageOpen {
                auto: boolean(&map, "auto").unwrap_or(false),
            }),
            "hotkeys.listen" => Some(Self::HotkeysListen(boolean(&map, "on")?)),
            "mini" => Some(Self::Mini(boolean(&map, "on")?)),
            "queue" => Some(Self::Queue(boolean(&map, "on")?)),
            "history.get" => Some(Self::HistoryGet(history::Query {
                text: text(&map, "q").chars().take(200).collect(),
                order: match text(&map, "order").as_str() {
                    "month" => history::Order::Month,
                    "ever" => history::Order::Ever,
                    _ => history::Order::Recent,
                },
            })),
            "resume" => Some(Self::Resume),
            "sleep" => {
                let minutes = number(&map, "minutes").filter(|n| *n >= 1.0);
                Some(Self::Sleep(match minutes {
                    _ if boolean(&map, "song") == Some(true) => sleep::Request::SongEnd,
                    Some(n) => sleep::Request::Minutes(n.min(f64::from(sleep::MAX_MINUTES)) as u32),
                    None => sleep::Request::Off,
                }))
            }
            "history.clear" => Some(Self::HistoryClear),
            "update.check" => Some(Self::UpdateCheck),
            "update.install" => Some(Self::UpdateInstall),
            "update.notes" => Some(Self::UpdateNotes),
            "settings.set" => {
                let settings = map.get("settings")?;
                settings
                    .is_object()
                    .then(|| Self::SettingsSet(Settings::from_value(settings)))
            }
            _ => None,
        }
    }
}

/// Mensajes de Rust a la interfaz.
pub mod to_ui {
    use super::{Downloads, PlayerState, Queue};
    use crate::{
        history::{HistoryItem, Last, Query},
        lyrics::Lyrics,
        plan::Plan,
        settings::{HotkeyError, Settings},
        theme,
    };
    use serde_json::{json, Value};

    pub fn state(state: &PlayerState) -> Value {
        let mut value = serde_json::to_value(state).unwrap_or_else(|_| json!({}));
        value["type"] = json!("state");
        value
    }

    /// La página se carga de nuevo: lo que se sabía de la canción ya no vale.
    pub fn loading() -> Value {
        json!({"type": "loading"})
    }

    /// No se puede volver a cargar todavía: algo suena.
    pub fn busy() -> Value {
        json!({"type": "busy"})
    }

    /// `queue`: la cola está desplegada. `up`: hacia arriba, porque debajo no cabe.
    pub fn mini(on: bool, queue: bool, up: bool) -> Value {
        json!({"type": "mini", "on": on, "queue": queue, "up": up})
    }

    pub fn queue(queue: &Queue) -> Value {
        let mut value = json!(queue);
        value["type"] = json!("queue");
        value
    }

    pub fn search() -> Value {
        json!({"type": "search"})
    }

    pub fn show_downloads() -> Value {
        json!({"type": "showDownloads"})
    }

    pub fn downloads(downloads: &Downloads) -> Value {
        let mut value = json!(downloads);
        value["type"] = json!("downloads");
        value
    }

    pub fn plan(plan: Plan) -> Value {
        json!({"type": "plan", "plan": plan.as_str()})
    }

    pub fn bridge(ok: bool, reason: &str, away: bool) -> Value {
        json!({"type": "bridge", "ok": ok, "reason": reason, "away": away})
    }

    pub fn lyrics(video_id: &str, lyrics: &Lyrics) -> Value {
        let (kind, lines, text) = match lyrics {
            Lyrics::Synced(lines, text) => ("synced", json!(lines), text.as_str()),
            Lyrics::Plain(text) => ("plain", json!([]), text.as_str()),
            Lyrics::None => ("none", json!([]), ""),
            Lyrics::Error => ("error", json!([]), ""),
        };
        json!({"type": "lyrics", "videoId": video_id, "kind": kind, "lines": lines, "text": text})
    }

    pub fn history(items: &[HistoryItem], query: &Query) -> Value {
        json!({"type": "history", "items": items, "q": query.text, "order": query.order})
    }

    /// La canción que se puede retomar, o null.
    pub fn last(last: Option<&Last>) -> Value {
        json!({"type": "last", "item": last})
    }

    pub fn settings(settings: &Settings, hotkey_errors: &[HotkeyError]) -> Value {
        json!({"type": "settings", "version": env!("CARGO_PKG_VERSION"), "settings": settings, "hotkeyErrors": hotkey_errors, "themes": theme::THEMES})
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        lyrics::Lyrics,
        plan::Plan,
        settings::{HotkeyError, HotkeyReason},
        theme,
    };

    const STATE: &str = r#"{"type":"state","videoId":"abc","title":"T","artist":"A","album":null,
        "artUrl":"https://i.ytimg.com/a.jpg","duration":200.5,"position":3,"playing":true,"volume":55,
        "muted":false,"liked":null,"repeat":"all","shuffle":true,"ad":false,"itag":251,"premiumFormats":null,"signedIn":true,
        "isVideo":null,"path":"/watch","extra":1}"#;

    #[test]
    fn downloads_are_cleaned() {
        let raw = r#"{"type":"downloads","total":3,"done":1,"failed":-1,"progress":7,"items":[
            {"id":"a","title":"T","artist":"A","state":"active","progress":0.4},
            {"id":"b","state":"raro"}, 5, {"id":"c","state":"done","progress":"x"}]}"#;
        let Some(BridgeMessage::Downloads(d)) = BridgeMessage::parse(raw) else {
            panic!("no son descargas")
        };
        assert_eq!((d.total, d.done, d.failed, d.progress), (3, 1, 0, 1.0));
        let seen: Vec<_> = d
            .items
            .iter()
            .map(|i| (i.id.as_str(), i.progress))
            .collect();
        assert_eq!(seen, [("a", 0.4), ("c", 0.0)]);
        assert_eq!(to_ui::downloads(&d)["type"], "downloads");
        assert_eq!(
            BridgeMessage::parse(r#"{"type":"showDownloads"}"#),
            Some(BridgeMessage::ShowDownloads)
        );
        assert_eq!(to_ui::show_downloads(), json!({"type":"showDownloads"}));
    }

    #[test]
    fn the_song_download_is_cleaned_and_asked_with_an_identifier() {
        let state = |download: Value| {
            let raw = json!({"type":"state","ad":false,"download":download}).to_string();
            match BridgeMessage::parse(&raw) {
                Some(BridgeMessage::State(s)) => s.download,
                other => panic!("{other:?}"),
            }
        };
        let song = state(json!({"state":"active","progress":3,"inList":true})).unwrap();
        assert_eq!(
            json!(song),
            json!({"state":"active","progress":1.0,"inList":true})
        );
        for bad in [json!(null), json!("done"), json!({"state":"raro"})] {
            assert_eq!(state(bad), None);
        }
        let raw = r#"{"type":"cmd","cmd":"download","on":true,"id":"abc"}"#;
        let Some(UiMessage::Cmd(command)) = UiMessage::parse(raw) else {
            panic!("no es una orden")
        };
        assert_eq!(
            command.to_json(),
            json!({"cmd":"download","on":true,"id":"abc"})
        );
        for bad in [r#""on":true"#, r#""id":"abc""#, r#""on":true,"id":"""#] {
            let raw = format!(r#"{{"type":"cmd","cmd":"download",{bad}}}"#);
            assert_eq!(UiMessage::parse(&raw), None, "{bad}");
        }
    }

    #[test]
    fn the_queue_is_cleaned_and_jumps_need_an_identifier() {
        let raw = r#"{"type":"queue","current":4,"items":[
            {"index":4,"id":"a","title":"T","artist":"A","length":"3:34","artUrl":"https://i.ytimg.com/a.jpg"},
            {"index":-1,"id":"b"}, {"index":6}, 5, {"index":7,"id":"c","title":9}]}"#;
        let Some(BridgeMessage::Queue(q)) = BridgeMessage::parse(raw) else {
            panic!("no es una cola")
        };
        assert_eq!(q.current, Some(4));
        let seen: Vec<_> = q.items.iter().map(|i| (i.index, i.id.as_str())).collect();
        assert_eq!(seen, [(4, "a"), (7, "c")]);
        let v = to_ui::queue(&q);
        assert_eq!((&v["type"], &v["current"]), (&json!("queue"), &json!(4)));
        assert_eq!(v["items"][0]["artUrl"], "https://i.ytimg.com/a.jpg");

        let raw = r#"{"type":"cmd","cmd":"jump","index":7,"id":"c"}"#;
        let Some(UiMessage::Cmd(jump)) = UiMessage::parse(raw) else {
            panic!("no es un salto")
        };
        assert_eq!(jump.to_json(), json!({"cmd":"jump","index":7,"id":"c"}));
        for bad in [
            r#"{"type":"cmd","cmd":"jump","index":7}"#,
            r#"{"type":"cmd","cmd":"jump","index":-7,"id":"c"}"#,
            r#"{"type":"queue"}"#,
        ] {
            assert_eq!(UiMessage::parse(bad), None, "{bad}");
        }
    }

    #[test]
    fn state_round_trip_keeps_contract_names_and_nulls() {
        let Some(BridgeMessage::State(state)) = BridgeMessage::parse(STATE) else {
            panic!("no es un estado")
        };
        assert_eq!(state.itag, Some(251));
        let v = to_ui::state(&state);
        for key in [
            "type",
            "videoId",
            "title",
            "artist",
            "album",
            "artUrl",
            "duration",
            "position",
            "playing",
            "volume",
            "muted",
            "liked",
            "disliked",
            "expanded",
            "dressed",
            "repeat",
            "ad",
            "itag",
            "premiumFormats",
            "signedIn",
            "isVideo",
            "bitrate",
            "path",
        ] {
            assert!(v.get(key).is_some(), "falta {key}");
        }
        assert!(v["liked"].is_null() && v["album"].is_null());
        assert!(v.get("extra").is_none());
        assert_eq!(v["repeat"], "all");
        assert_eq!(v["shuffle"], true);
    }

    #[test]
    fn wrong_field_types_become_unknown() {
        let raw = r#"{"type":"state","ad":false,"volume":900,"itag":"x","premiumFormats":"yes","repeat":"x","shuffle":"x","duration":-4}"#;
        let Some(BridgeMessage::State(s)) = BridgeMessage::parse(raw) else {
            panic!()
        };
        assert_eq!(s.repeat, None);
        assert_eq!(s.shuffle, None);
        assert_eq!(
            (s.volume, s.itag, s.premium_formats, s.duration),
            (100.0, None, None, 0.0)
        );
    }

    #[test]
    fn an_unknown_ad_state_stays_unknown() {
        for ad in ["null", "5"] {
            let raw = format!(r#"{{"type":"state","ad":{ad}}}"#);
            let Some(BridgeMessage::State(s)) = BridgeMessage::parse(&raw) else {
                panic!()
            };
            assert_eq!(s.ad, None);
            assert!(to_ui::state(&s)["ad"].is_null());
        }
        assert_eq!(
            BridgeMessage::parse(r#"{"type":"hello"}"#),
            Some(BridgeMessage::Hello)
        );
        assert_eq!(
            UiMessage::parse(r#"{"type":"page.open"}"#),
            Some(UiMessage::PageOpen { auto: false })
        );
    }

    #[test]
    fn malformed_messages_are_ignored() {
        for raw in [
            "",
            "x",
            "[]",
            "null",
            "{}",
            r#"{"type":5}"#,
            r#"{"type":"otro"}"#,
            r#"{"type":"state"}"#,
            r#"{"type":"bridge"}"#,
        ] {
            assert_eq!(BridgeMessage::parse(raw), None, "{raw}");
        }
        for raw in [
            "{",
            r#"{"type":"cmd"}"#,
            r#"{"type":"cmd","cmd":"boom"}"#,
            r#"{"type":"cmd","cmd":"seek"}"#,
            r#"{"type":"cmd","cmd":"volume","value":"9"}"#,
            r#"{"type":"layout","x":1}"#,
            r#"{"type":"settings.set","settings":3}"#,
        ] {
            assert_eq!(UiMessage::parse(raw), None, "{raw}");
        }
    }

    #[test]
    fn every_command_round_trips() {
        for name in [
            "toggle",
            "play",
            "pause",
            "next",
            "prev",
            "like",
            "dislike",
            "menu",
            "account",
            "closeMenu",
            "expand",
            "shuffle",
            "repeat",
        ] {
            let raw = format!(r#"{{"type":"cmd","cmd":"{name}"}}"#);
            let Some(UiMessage::Cmd(c)) = UiMessage::parse(&raw) else {
                panic!("{name}")
            };
            assert_eq!(c.to_json()["cmd"], name);
        }
        assert_eq!(
            UiMessage::parse(r#"{"type":"cmd","cmd":"volume","value":140}"#),
            Some(UiMessage::Cmd(Command::Volume(100.0)))
        );
        assert_eq!(
            UiMessage::parse(r#"{"type":"cmd","cmd":"seek","position":12.5}"#),
            Some(UiMessage::Cmd(Command::Seek(12.5)))
        );
    }

    #[test]
    fn open_only_accepts_internal_paths() {
        let open =
            |p: &str| UiMessage::parse(&json!({"type":"cmd","cmd":"open","path":p}).to_string());
        assert!(open("/search?q=hola").is_some());
        for bad in [
            "//evil.example",
            "https://evil.example",
            "/\\evil.example",
            "search",
            "/a\nb",
            "",
        ] {
            assert_eq!(open(bad), None, "{bad}");
        }
    }

    #[test]
    fn outgoing_messages_follow_the_contract() {
        assert_eq!(
            to_ui::plan(Plan::SignedOut),
            json!({"type":"plan","plan":"signedOut"})
        );
        let l = to_ui::lyrics(
            "v",
            &Lyrics::Synced(vec![(1.5, "hola".into())], "hola".into()),
        );
        assert_eq!(
            l,
            json!({"type":"lyrics","videoId":"v","kind":"synced","lines":[[1.5,"hola"]],"text":"hola"})
        );
        let s = to_ui::settings(
            &Settings::default(),
            &[HotkeyError {
                action: "next",
                reason: HotkeyReason::InUse,
            }],
        );
        assert_eq!(s["settings"]["hotkeys"]["toggle"], "Ctrl+Alt+F9");
        assert_eq!(s["settings"]["tray"], false);
        assert_eq!(s["settings"]["theme"], "croon");
        assert_eq!(s["themes"].as_array().unwrap().len(), theme::THEMES.len());
        assert_eq!(s["themes"][0]["id"], "croon");
        assert_eq!(s["themes"][0]["colors"]["fondo"], "#12503f");
        assert_eq!(
            s["hotkeyErrors"],
            json!([{"action": "next", "reason": "inUse"}])
        );
    }
}

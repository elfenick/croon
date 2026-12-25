//! Une las piezas: recibe mensajes, aplica las reglas y responde.

use crate::{
    hotkeys::Registered,
    identity,
    media::Media,
    system::{self, Screen},
    taskbar::Taskbar,
    tray::{self, Tray},
    update::{self, Ask},
    web::{colors_script, dress_script, songs_script, Views},
    Event,
};
use croon_core::{
    ads, history,
    lang::{self, say},
    layout::{self, Area, Placement},
    lyrics::{Lyrics, Query, Settler},
    messages::{
        to_ui, BridgeMessage, Command, Downloads, LayoutRequest, PlayerState, Queue, UiMessage,
    },
    navigation::{self, is_music, is_sign_in_page, MUSIC_ORIGIN},
    plan::{self, Plan, PlanTracker},
    recovery::Limiter,
    settings::{self, HotkeyError, Settings, Stored},
    sleep,
    update::Update,
};
use rusqlite::Connection;
use serde_json::Value;
use std::{
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc::Sender,
        Arc,
    },
    time::{Duration, Instant},
};
use tao::{
    dpi::{LogicalSize, PhysicalPosition, PhysicalSize},
    event_loop::EventLoopProxy,
    platform::windows::WindowExtWindows,
    window::{Window, WindowId},
};
use windows::Win32::Foundation::HWND;
use wry::{MemoryUsageLevel, Rect, WebViewExtWindows};

const VOLUME_STEP: f64 = 5.0;
const BRIDGE_PATIENCE: Duration = Duration::from_secs(20);
/// Cada cuánto se repite, como mucho, la orden del aspecto.
const DRESS_AGAIN: Duration = Duration::from_secs(5);
/// Lo que puede tardar Google en devolver a YouTube Music antes de ir directamente.
const RETURN_PATIENCE: Duration = Duration::from_secs(8);
/// Cuándo se explica qué hacer si el inicio de sesión no avanza.
const SIGN_IN_HINT: Duration = Duration::from_secs(25);

/// Cada cuánto se apunta por dónde va la canción.
const LAST_EVERY: Duration = Duration::from_secs(10);
/// Lo que se espera a que cargue la canción que se retoma. Antes puede haber anuncios.
const RESUME_PATIENCE: Duration = Duration::from_secs(300);

/// Si en este tiempo no llega la canción, se puede volver a pedir.
const RESUME_AGAIN: Duration = Duration::from_secs(7);
const RESUME_TRIES: u8 = 3;

/// La canción de la última vez, de camino a donde se quedó.
struct Resuming {
    last: history::Last,
    /// Cuándo se le pidió a la página.
    opened: Option<Instant>,
    opens: u8,
    /// Lo mismo con el salto a la posición.
    sought: Option<Instant>,
    seeks: u8,
    until: Instant,
}

/// Lo que tarda la ventana en cambiar de tamaño.
const GLIDE: Duration = Duration::from_millis(280);
/// Se insiste un poco en el destino: al cambiar de pantalla Windows puede corregir el tamaño.
const GLIDE_END: Duration = Duration::from_millis(330);

/// La ventana de camino a otro sitio y tamaño.
struct Glide {
    from: Area,
    to: Area,
    start: Instant,
    /// Tamaño de la interfaz durante todo el camino: redibujarla en cada paso iría a tirones.
    /// La ventana la descubre o la tapa.
    ui: PhysicalSize<u32>,
    /// La interfaz va pegada al borde de abajo, que es el que no se mueve.
    from_below: bool,
}

/// Tamaño mínimo de la ventana normal.
pub const MIN_WINDOW: LogicalSize<f64> = LogicalSize::new(900.0, 600.0);

/// Zona de la página hasta que la interfaz diga la suya.
pub const FIRST_LAYOUT: LayoutRequest = LayoutRequest {
    x: 0.0,
    y: 52.0,
    w: 1280.0,
    h: 604.0,
    visible: true,
};

pub struct App {
    pub window: Window,
    views: Views,
    db: Connection,
    settings_path: PathBuf,
    stored: Stored,
    hotkeys: Registered,
    hotkey_errors: Vec<HotkeyError>,
    lookups: Sender<Query>,
    updates: Sender<Ask>,
    update: Update,
    media: Option<Media>,
    taskbar: Taskbar,
    tray: Tray,
    sleep: sleep::Timer,
    history: history::Query,
    last: Option<history::Last>,
    last_saved: Instant,
    resuming: Option<Resuming>,
    /// La que sonaba al vaciar el historial: no se vuelve a apuntar.
    forgotten: String,
    proxy: EventLoopProxy<Event>,
    started: Instant,
    ui_ready: bool,
    ui_asleep: bool,
    page_is_music: bool,
    /// La página no llegó a cargarse: Windows muestra un error en su lugar.
    page_failed: bool,
    page_reloads: Limiter,
    ui_reloads: Limiter,
    state: Option<PlayerState>,
    plan: PlanTracker,
    /// Lo último que se pidió a esta página sobre su aspecto.
    /// None: aún no se le ha pedido nada.
    dressed: Option<bool>,
    /// La última vez que se repitió la orden del aspecto porque la página no la cumplía.
    dress_again: Instant,
    /// Huella de la cuenta con la sesión iniciada.
    account: String,
    /// Igual, sobre preferir la canción al vídeo.
    songs: Option<bool>,
    bridge: Option<(bool, String)>,
    /// Cuándo se da por perdido al puente si no dice nada.
    bridge_deadline: Option<Instant>,
    /// La sesión ya está iniciada y la página va de vuelta: hasta cuándo se la espera.
    return_deadline: Option<Instant>,
    sign_in_hint: Option<Instant>,
    counter: history::PlayCounter,
    song: Settler,
    lyrics: Option<(String, Lyrics)>,
    downloads: Option<Downloads>,
    queue: Queue,
    layout: LayoutRequest,
    last_visible: Option<LayoutRequest>,
    placement: Option<Placement>,
    /// Modo mini: ventana pequeña que solo enseña la página si hace falta.
    mini: bool,
    mini_size: Option<(f64, f64)>,
    /// Lo último que tuvo el teclado fue la página oficial, no la interfaz.
    page_has_keyboard: bool,
    ui_place: Option<(i32, PhysicalSize<u32>)>,
    /// Cuánto se corrió la ventana mini al crecer, para devolverla a su sitio.
    mini_shift: (i32, i32),
    /// La cola del modo mini está desplegada, y si la interfaz ya la enseña: al recogerla no la
    /// quita hasta que la ventana ha terminado de encoger.
    queue_open: bool,
    queue_shown: bool,
    queue_up: bool,
    glide: Option<Glide>,
    /// Hay un cuadro de la animación sin atender: no hace falta pedir otro.
    frame_waiting: Arc<AtomicBool>,
    /// Volumen pedido hace poco, por si el estado aún trae el anterior.
    volume: Option<(f64, Instant)>,
}

impl App {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        window: Window,
        views: Views,
        db: Connection,
        settings_path: PathBuf,
        stored: Stored,
        lookups: Sender<Query>,
        updates: Sender<Ask>,
        media: Option<Media>,
        taskbar: Taskbar,
        tray: Tray,
        proxy: EventLoopProxy<Event>,
        started: Instant,
    ) -> Self {
        let mut hotkeys = Registered::new();
        let hotkey_errors = hotkeys.apply(&stored.settings.hotkeys);
        let last = history::last(&db);
        let mut app = Self {
            window,
            views,
            db,
            settings_path,
            stored,
            hotkeys,
            hotkey_errors,
            lookups,
            updates,
            update: Update::default(),
            media,
            taskbar,
            tray,
            sleep: sleep::Timer::default(),
            history: history::Query::default(),
            last,
            last_saved: Instant::now(),
            resuming: None,
            forgotten: String::new(),
            proxy,
            started,
            ui_ready: false,
            ui_asleep: false,
            page_is_music: true,
            page_failed: false,
            page_reloads: Limiter::default(),
            ui_reloads: Limiter::default(),
            state: None,
            plan: PlanTracker::default(),
            dressed: None,
            dress_again: Instant::now(),
            account: String::new(),
            songs: None,
            bridge: None,
            bridge_deadline: None,
            return_deadline: None,
            sign_in_hint: None,
            counter: history::PlayCounter::default(),
            song: Settler::default(),
            lyrics: None,
            downloads: None,
            queue: Queue::default(),
            layout: FIRST_LAYOUT,
            last_visible: None,
            placement: None,
            mini: false,
            mini_size: None,
            page_has_keyboard: false,
            ui_place: None,
            mini_shift: (0, 0),
            queue_open: false,
            queue_shown: false,
            queue_up: false,
            glide: None,
            frame_waiting: Arc::default(),
            volume: None,
        };
        app.tray.set(app.stored.settings.tray);
        app.place_page();
        app
    }

    pub fn handle(&mut self, event: Event) {
        match event {
            Event::FromPage(raw) => self.page_message(&raw),
            Event::FromUi(raw) => self.ui_message(&raw),
            Event::PageStarted(url) => self.page_started(&url),
            Event::OpenInBrowser(url) => system::open_in_browser(&url),
            Event::PageMoving(url) => self.page_moving(&url),
            Event::YoutubeAsked(url) => {
                if self.page_is_music {
                    system::open_in_browser(&url);
                } else {
                    self.back_to_music("YouTube");
                }
            }
            Event::PageFailed => self.page_not_loaded(),
            Event::ViewFailed { page } => self.view_failed(page),
            Event::SignInClosed => self.views.sign_in.close(),
            // Las atiende el bucle principal: en todas se cierra Croon.
            Event::BrowserFailed | Event::UpdateReady { .. } | Event::Tray(tray::Ask::Quit) => {}
            Event::Tray(tray::Ask::Show) => {
                system::leave_tray(self.hwnd());
                system::show(self.hwnd());
            }
            Event::TrayLost => {
                self.tray.again();
                if !self.tray.is_on() && system::in_tray(self.hwnd()) {
                    // Sin icono nadie podría volver a ella.
                    system::show(self.hwnd());
                }
            }
            Event::Update(update) => {
                self.tell(&update.to_json());
                self.update = update;
            }
            Event::Hotkey(id) => self.hotkey(id),
            Event::Media(command) => self.command(command),
            Event::ViewFocused { page } => self.page_has_keyboard = page,
            Event::TaskbarReady => self.taskbar.attach(),
            Event::TaskbarColors => self.taskbar.repaint(),
            Event::Frame => {
                self.frame_waiting.store(false, Ordering::Relaxed);
                self.glide_step();
            }
            Event::Lyrics {
                key,
                video_id,
                lyrics,
            } => {
                // Una respuesta tardía de otra canción se descarta.
                if key == self.song.key() {
                    self.tell(&to_ui::lyrics(&video_id, &lyrics));
                    self.lyrics = Some((video_id, lyrics));
                }
            }
        }
    }

    fn tell(&self, message: &Value) {
        // Minimizada no pinta nada: al volver recibe de golpe lo último de todo.
        if self.ui_ready && !self.ui_asleep {
            let script = format!("window.croon && window.croon.receive({message});");
            if self.views.ui.evaluate_script(&script).is_err() {
                system::log("la interfaz no recibe mensajes");
            }
        }
    }

    fn page_message(&mut self, raw: &str) {
        match BridgeMessage::parse(raw) {
            Some(BridgeMessage::State(state)) => self.new_state(*state),
            Some(BridgeMessage::Downloads(downloads)) => {
                self.tell(&to_ui::downloads(&downloads));
                self.downloads = Some(downloads);
                return;
            }
            Some(BridgeMessage::Queue(queue)) => {
                self.tell(&to_ui::queue(&queue));
                self.queue = queue;
                return;
            }
            Some(BridgeMessage::Search) => {
                let _ = self.views.ui.focus();
                self.tell(&to_ui::search());
                return;
            }
            Some(BridgeMessage::ShowDownloads) => {
                let _ = self.views.ui.focus();
                self.tell(&to_ui::show_downloads());
                return;
            }
            Some(BridgeMessage::Hello) => {
                // El puente lo quita por su cuenta si hay un anuncio.
                self.color();
                self.dress(self.stored.settings.dress);
                self.prefer_songs(self.stored.settings.songs && self.stored.premium_seen);
                return;
            }
            Some(BridgeMessage::Bridge { ok, reason }) => {
                system::log(match (ok, reason.as_str()) {
                    (true, _) => "puente conectado",
                    (false, "autoplay") => "la página pide pulsar reproducir",
                    (false, _) => "puente sin control",
                });
                if ok {
                    // El puente habla: la página sí cargó, aunque antes fallara otra dirección.
                    self.page_failed = false;
                }
                self.set_bridge(ok, reason);
                if self.mini {
                    self.place_page();
                }
            }
            None => return,
        }
        self.bridge_deadline = None;
    }

    fn set_bridge(&mut self, ok: bool, reason: String) {
        self.tell(&to_ui::bridge(ok, &reason, !self.page_is_music));
        self.bridge = Some((ok, reason));
    }

    /// Cuándo hay que llamar a `tick`.
    pub fn next_deadline(&self) -> Option<Instant> {
        let lookup = self
            .song
            .due()
            .map(|at| self.started + Duration::from_secs_f64(at));
        [
            self.bridge_deadline,
            self.return_deadline,
            self.sign_in_hint,
            // Minimizada espera a que alguien la devuelva.
            self.glide
                .as_ref()
                .filter(|_| !self.ui_asleep)
                .map(|g| g.start + GLIDE_END),
            lookup,
            self.sleep
                .due()
                .map(|at| self.started + Duration::from_secs_f64(at)),
        ]
        .into_iter()
        .flatten()
        .min()
    }

    pub fn tick(&mut self) {
        if self.bridge_deadline.is_some_and(|at| at <= Instant::now()) {
            self.bridge_deadline = None;
            system::log("el puente no responde");
            self.set_bridge(false, "noAnswer".into());
        }
        // Lo normal es que llegue antes el último cuadro.
        self.glide_step();
        let past = |at: Option<Instant>| at.is_some_and(|at| at <= Instant::now());
        if past(self.return_deadline) {
            self.back_to_music("la espera");
        }
        if past(self.sign_in_hint) {
            self.sign_in_hint = None;
            self.set_bridge(false, "signInHint".into());
        }
        if self.sleep.fire(self.clock() + 0.01) {
            system::log("temporizador: se pausa");
            self.command(Command::SleepPause);
            self.tell(&self.sleep.to_json(self.clock()));
        }
        // Un poco de margen: el despertador y este reloj redondean distinto.
        if let Some(query) = self.song.ready(self.clock() + 0.01) {
            let _ = self.lookups.send(query);
        }
    }

    fn clock(&self) -> f64 {
        self.started.elapsed().as_secs_f64()
    }

    /// None si no se sabe si hay un anuncio. Fuera del reproductor no puede haberlo.
    fn ad(&self) -> Option<bool> {
        if !self.page_is_music || self.page_failed {
            return Some(false);
        }
        self.state.as_ref().and_then(|s| s.ad)
    }

    fn page_not_loaded(&mut self) {
        // El puente ya contó algo de esta página: se cortó el final de su carga, pero funciona.
        if self.state.is_some() {
            return;
        }
        system::log("la página no se pudo cargar");
        self.page_failed = true;
        self.bridge_deadline = None;
        self.set_bridge(false, "loadFailed".into());
    }

    fn view_failed(&mut self, page: bool) {
        let clock = self.clock();
        let (view, reloads, name) = if page {
            (&self.views.page, &mut self.page_reloads, "la página")
        } else {
            (&self.views.ui, &mut self.ui_reloads, "la interfaz")
        };
        let again = reloads.allow(clock);
        system::log(&format!("se cerró {name}; se recarga: {again}"));
        if again {
            let _ = view.reload();
        }
        if page {
            self.no_state();
            self.page_failed = true;
            self.bridge_deadline = None;
            let reason = if again { "crashed" } else { "crashedAgain" };
            self.set_bridge(false, reason.into());
            self.place_page();
        } else {
            self.ui_ready = false;
            if !again {
                system::error_box(
                    say(
                        "Croon's interface keeps failing.\n\nClose Croon and open it again.",
                        "La interfaz de Croon falla una y otra vez.\n\nCierra Croon y vuelve a abrirlo.",
                    ),
                );
            }
        }
    }

    fn open_page(&mut self, auto: bool) {
        let status = ads::PageStatus {
            music: self.page_is_music,
            failed: self.page_failed,
            bridge_ok: self.bridge.as_ref().is_some_and(|b| b.0),
            ad: self.state.as_ref().map(|s| s.ad),
            audible: self.views.audible(),
        };
        if ads::may_reload(status, auto) {
            system::log("se vuelve a cargar YouTube Music");
            let _ = self.views.page.load_url(MUSIC_ORIGIN);
        } else if !auto && !status.bridge_ok {
            self.tell(&to_ui::busy());
        }
    }

    /// Con la sesión recién iniciada Google encadena varias direcciones, y a veces no llega.
    fn page_moving(&mut self, url: &str) {
        if self.page_is_music {
            return;
        }
        system::log(&format!("de camino: {}", navigation::for_log(url)));
        if self.return_deadline.is_none() && navigation::is_way_back(url) {
            self.return_deadline = Some(Instant::now() + RETURN_PATIENCE);
        }
    }

    fn back_to_music(&mut self, from: &str) {
        self.return_deadline = None;
        self.sign_in_hint = None;
        system::log(&format!("de vuelta a YouTube Music tras {from}"));
        let _ = self.views.page.load_url(MUSIC_ORIGIN);
    }

    fn page_started(&mut self, url: &str) {
        self.sign_in_hint = is_sign_in_page(url).then(|| Instant::now() + SIGN_IN_HINT);
        if !navigation::is_way_back(url) {
            self.return_deadline = None;
        }
        self.page_is_music = is_music(url);
        self.page_failed = false;
        self.no_state();
        if let Some(media) = &mut self.media {
            media.clear();
        }
        self.queue = Queue::default();
        self.tell(&to_ui::queue(&self.queue));
        self.dressed = None;
        self.songs = None;
        self.volume = None;
        if self.page_is_music {
            self.bridge_deadline = Some(Instant::now() + BRIDGE_PATIENCE);
        } else {
            // Fuera de la página de música la cuenta puede cambiar: el plan se vuelve a comprobar.
            self.bridge_deadline = None;
            self.new_account();
            // La interfaz pone el texto de cada motivo en su idioma.
            let reason = if is_sign_in_page(url) {
                "googleSignIn"
            } else {
                "outside"
            };
            self.set_bridge(false, reason.into());
        }
        self.place_page();
    }

    /// La página empieza de nuevo: no suena nada, y se puede retomar la última canción.
    fn no_state(&mut self) {
        self.state = None;
        if let Some(resuming) = &mut self.resuming {
            // La página de antes ya no la va a abrir.
            resuming.opened = None;
            resuming.sought = None;
        }
        self.taskbar.update(None);
        self.tray.update(None);
        self.sleep.see(None, self.clock());
        self.tell(&to_ui::loading());
        self.tell(&to_ui::last(self.last.as_ref()));
    }

    /// Nada de lo que se sabía de la cuenta anterior vale para esta.
    fn new_account(&mut self) {
        let before = self.plan.plan();
        self.plan.reset();
        self.stored.premium_seen = false;
        self.account.clear();
        if self.downloads.take().is_some() {
            self.tell(&to_ui::downloads(&Downloads::default()));
        }
        self.plan_changed(before);
    }

    fn plan_changed(&mut self, before: Plan) {
        if self.plan.plan() != before {
            system::log(&format!("plan: {}", self.plan.plan().as_str()));
            self.tell(&to_ui::plan(self.plan.plan()));
            self.place_page();
        }
    }

    fn new_state(&mut self, state: PlayerState) {
        if state.signed_in == Some(false) && !self.account.is_empty() {
            self.new_account();
        }
        if !state.account.is_empty() && state.account != self.account {
            // La primera desde que se abrió Croon es la misma de la última vez.
            if !self.account.is_empty() {
                system::log("la cuenta ha cambiado");
                self.new_account();
            }
            self.account.clone_from(&state.account);
        }
        let before = self.plan.plan();
        self.plan.update(&state, self.stored.premium_seen);
        self.plan_changed(before);
        self.tell(&to_ui::state(&state));
        if self
            .counter
            .update(&state, self.started.elapsed().as_secs_f64())
        {
            match history::add(&self.db, &state, system::now()) {
                Ok(()) => self.send_history(),
                Err(_) => system::log("no se pudo guardar el historial"),
            }
        }
        self.look_for_lyrics(&state);
        if let Some(media) = &mut self.media {
            media.update(&state);
        }
        self.taskbar.update(Some(&state));
        self.tray.update(Some(&state));
        self.sleep.see(Some(&state), self.clock());
        self.remember(&state);
        // Cada canción puede estrenar sesión de sonido, por ejemplo tras cambiar de altavoces.
        let before = self.state.as_ref();
        if state.playing
            && before.is_none_or(|b| !b.playing || b.video_id != state.video_id || b.ad != state.ad)
        {
            identity::name_sound();
        }
        let seen = plan::remember(self.plan.plan(), self.stored.premium_seen);
        if seen != self.stored.premium_seen {
            // Se guarda ya: si Windows se apaga con Croon abierto no habría otra ocasión.
            self.stored.premium_seen = seen;
            self.save_settings();
        }
        let ad_changed = self.state.as_ref().map(|s| s.ad) != Some(state.ad);
        self.state = Some(state);
        self.keep_resuming();
        self.dress_page();
        if ad_changed {
            self.place_page();
        }
    }

    /// Apunta la canción y por dónde va, de vez en cuando y al pausar.
    fn remember(&mut self, state: &PlayerState) {
        // De camino a donde se quedó, la posición todavía no es la buena.
        if self.resuming.is_some() {
            return;
        }
        let Some(last) = history::Last::of(state) else {
            return;
        };
        if last.video_id == self.forgotten {
            return;
        }
        self.forgotten.clear();
        let same = self
            .last
            .as_ref()
            .is_some_and(|l| l.video_id == last.video_id);
        let paused = !state.playing && self.state.as_ref().is_some_and(|s| s.playing);
        if same && !paused && self.last_saved.elapsed() < LAST_EVERY {
            return;
        }
        self.last_saved = Instant::now();
        if self.last.as_ref() != Some(&last) {
            if history::save_last(&self.db, &last).is_err() {
                system::log("no se pudo guardar la última canción");
            }
            self.last = Some(last);
        }
    }

    fn resume(&mut self) {
        let empty = self.state.as_ref().is_none_or(|s| s.video_id.is_empty());
        // Fuera de YouTube Music no: cortaría, por ejemplo, un inicio de sesión.
        if !empty || !self.page_is_music || self.page_failed {
            return;
        }
        let busy = self.resuming.as_ref().is_some_and(|r| match r.opened {
            Some(at) => at.elapsed() < RESUME_AGAIN,
            None => r.until > Instant::now(),
        });
        if let (Some(last), false) = (&self.last, busy) {
            self.resuming = Some(Resuming {
                last: last.clone(),
                opened: None,
                opens: 0,
                sought: None,
                seeks: 0,
                until: Instant::now() + RESUME_PATIENCE,
            });
            self.keep_resuming();
        }
    }

    /// Abre la canción cuando se puede y, ya sonando, va a donde se quedó. Nunca sobre un anuncio.
    fn keep_resuming(&mut self) {
        let no_ad = self.page_is_music && self.ad() == Some(false);
        let Some(resuming) = &mut self.resuming else {
            return;
        };
        if resuming.until <= Instant::now() {
            self.resuming = None;
            return;
        }
        if !no_ad {
            return;
        }
        let song = self.state.as_ref().filter(|s| !s.video_id.is_empty());
        let Some(song) = song else {
            if resuming.opened.is_none() {
                if resuming.opens == RESUME_TRIES {
                    self.resuming = None;
                    return;
                }
                resuming.opened = Some(Instant::now());
                resuming.opens += 1;
                let path = resuming.last.path();
                self.command(Command::Open(path));
            }
            return;
        };
        let at = resuming.last.position;
        // Se puso otra cosa mientras tanto, o ya está donde se quedó.
        if song.video_id != resuming.last.video_id
            || song.position >= at - 3.0
            || resuming.seeks == RESUME_TRIES
        {
            self.resuming = None;
            return;
        }
        // Un anuncio que empiece justo ahora se traga el salto: por eso se comprueba y se repite.
        let waiting = resuming
            .sought
            .is_some_and(|at| at.elapsed() < Duration::from_secs(3));
        if song.playing && song.duration > 0.0 && !waiting {
            resuming.sought = Some(Instant::now());
            resuming.seeks += 1;
            self.command(Command::Seek(at));
        }
    }

    /// Al cerrar la ventana con el icono puesto, Croon sigue junto al reloj.
    pub fn hide_in_tray(&mut self) -> bool {
        // Con la interfaz rota hay que poder cerrarla de verdad.
        if !self.tray.is_on() || !self.ui_ready {
            return false;
        }
        self.save_settings();
        system::hide_in_tray(self.hwnd());
        true
    }

    /// Pone o quita el aspecto de Croon en la página. El puente comprueba además por su cuenta
    /// que no haya un anuncio, así que lo retira sin esperar a esta orden.
    fn dress_page(&mut self) {
        let state = self
            .state
            .as_ref()
            .filter(|_| self.page_is_music && !self.page_failed);
        let songs = state.is_some_and(|state| {
            plan::may_prefer_songs(self.plan.plan(), self.stored.premium_seen, state)
        });
        let wanted = self.stored.settings.dress && state.is_some_and(plan::may_dress);
        let differs = self.state.as_ref().is_some_and(|s| s.dressed != wanted);
        if differs && self.dressed == Some(wanted) && self.dress_again.elapsed() > DRESS_AGAIN {
            self.dress_again = Instant::now();
            self.dressed = None;
            system::log("se repite la orden del aspecto de la página");
        }
        self.dress(wanted);
        self.prefer_songs(songs && self.stored.settings.songs);
    }

    fn prefer_songs(&mut self, wanted: bool) {
        if self.songs != Some(wanted)
            && self
                .views
                .page
                .evaluate_script(&songs_script(wanted))
                .is_ok()
        {
            self.songs = Some(wanted);
        }
    }

    /// Los colores, a diferencia de lo demás, se quedan también durante un anuncio.
    fn color(&self) {
        let settings = &self.stored.settings;
        let script = colors_script(settings.dress, settings.theme());
        if self.views.page.evaluate_script(&script).is_err() {
            system::log("no se pudieron poner los colores");
        }
    }

    fn dress(&mut self, wanted: bool) {
        if self.dressed == Some(wanted) {
            return;
        }
        if self
            .views
            .page
            .evaluate_script(&dress_script(wanted))
            .is_ok()
        {
            self.dressed = Some(wanted);
        }
    }

    fn look_for_lyrics(&mut self, state: &PlayerState) {
        let known = [&state.video_id, &state.title, &state.artist]
            .iter()
            .all(|s| !s.is_empty());
        if !self.stored.settings.lyrics
            || state.ad != Some(false)
            || !known
            || state.duration <= 0.0
        {
            return;
        }
        let query = Query {
            video_id: state.video_id.clone(),
            title: state.title.clone(),
            artist: state.artist.clone(),
            album: state.album.clone(),
            duration: state.duration,
        };
        let clock = self.clock();
        if self.song.see(query, clock) {
            self.lyrics = None;
        }
    }

    fn ui_message(&mut self, raw: &str) {
        match UiMessage::parse(raw) {
            Some(UiMessage::Ready) => {
                self.ui_ready = true;
                system::log(&format!(
                    "interfaz lista en {} ms",
                    self.started.elapsed().as_millis()
                ));
                self.refresh_ui();
            }
            Some(UiMessage::Cmd(command)) => self.command(command),
            Some(UiMessage::PageOpen { auto }) => {
                if auto && matches!(self.lyrics, Some((_, Lyrics::Error))) {
                    // Ha vuelto la conexión: la letra que falló se busca otra vez.
                    self.song = Settler::default();
                    if let Some(state) = self.state.clone() {
                        self.look_for_lyrics(&state);
                    }
                }
                self.open_page(auto);
            }
            Some(UiMessage::HotkeysListen(on)) => {
                if on {
                    self.hotkeys.clear();
                } else {
                    self.hotkey_errors = self.hotkeys.apply(&self.stored.settings.hotkeys);
                }
            }
            Some(UiMessage::Layout(request)) => {
                self.layout = request;
                if request.visible {
                    self.last_visible = Some(request);
                }
                self.place_page();
            }
            Some(UiMessage::Mini(on)) => self.set_mini(on),
            Some(UiMessage::Queue(on)) => self.set_queue(on),
            Some(UiMessage::UpdateCheck) => {
                let _ = self.updates.send(Ask::Check);
            }
            // Dos clics seguidos no la descargan dos veces.
            Some(UiMessage::UpdateInstall)
                if !matches!(
                    self.update,
                    Update::Downloading { .. } | Update::Closing { .. }
                ) =>
            {
                let _ = self.updates.send(Ask::Install);
            }
            Some(UiMessage::UpdateInstall) => {}
            Some(UiMessage::UpdateNotes) => {
                if let Update::Available { version, .. } = &self.update {
                    if let Some(page) = update::notes_page(version) {
                        system::open_in_browser(&page);
                    }
                }
            }
            Some(UiMessage::HistoryGet(query)) => {
                self.history = query;
                self.send_history();
            }
            Some(UiMessage::Resume) => self.resume(),
            Some(UiMessage::Sleep(request)) => {
                let clock = self.clock();
                self.sleep.set(request, clock);
                self.sleep.see(self.state.as_ref(), clock);
                self.tell(&self.sleep.to_json(clock));
            }
            Some(UiMessage::HistoryClear) => {
                if history::clear(&self.db).is_err() {
                    system::log("no se pudo borrar el historial");
                }
                self.last = None;
                self.resuming = None;
                self.forgotten = self
                    .state
                    .as_ref()
                    .map(|s| s.video_id.clone())
                    .unwrap_or_default();
                self.tell(&to_ui::last(None));
                self.send_history();
            }
            Some(UiMessage::SettingsSet(settings)) => {
                self.hotkey_errors = self.hotkeys.apply(&settings.hotkeys);
                let _ = self.updates.send(Ask::Enabled(settings.updates));
                let look = |s: &Settings| (s.dress, s.theme.clone());
                let repaint = look(&settings) != look(&self.stored.settings);
                let translate = settings.language != self.stored.settings.language;
                self.stored.settings = settings;
                if translate {
                    lang::set(self.stored.settings.language());
                    self.taskbar.repaint();
                }
                if repaint {
                    let settings = &self.stored.settings;
                    self.views
                        .paint(&self.window, settings.dress, settings.theme());
                }
                self.tray.set(self.stored.settings.tray);
                self.save_settings();
                self.send_settings();
                self.color();
                self.dress_page();
                if self.mini {
                    self.window.set_always_on_top(self.stored.settings.pin);
                    self.fit_mini();
                }
                if !self.stored.settings.lyrics {
                    // Lo que estuviera pendiente de buscar ya no hace falta.
                    self.song = Settler::default();
                    self.lyrics = None;
                } else if let Some(state) = self.state.clone() {
                    self.look_for_lyrics(&state);
                }
            }
            None => {}
        }
    }

    fn refresh_ui(&self) {
        self.tell_mini();
        self.tell(&to_ui::queue(&self.queue));
        self.send_settings();
        self.tell(&self.update.to_json());
        self.tell(&to_ui::plan(self.plan.plan()));
        self.tell(&self.sleep.to_json(self.clock()));
        self.tell(&to_ui::last(self.last.as_ref()));
        if let Some((ok, reason)) = &self.bridge {
            self.tell(&to_ui::bridge(*ok, reason, !self.page_is_music));
        }
        if let Some(state) = &self.state {
            self.tell(&to_ui::state(state));
        }
        if let Some((video_id, lyrics)) = &self.lyrics {
            self.tell(&to_ui::lyrics(video_id, lyrics));
        }
        if let Some(downloads) = &self.downloads {
            self.tell(&to_ui::downloads(downloads));
        }
    }

    /// Lo último antes de cerrar.
    pub fn leave(&mut self) {
        self.save_settings();
        // Lo último que contó la página: como mucho, de hace un momento.
        self.last_saved = Instant::now()
            .checked_sub(LAST_EVERY)
            .unwrap_or(self.last_saved);
        if let Some(state) = self.state.clone() {
            self.remember(&state);
        }
        self.tray.set(false);
        system::leave_tray(self.hwnd());
        self.window.set_visible(false);
        system::exit_soon();
    }

    fn send_settings(&self) {
        self.tell(&to_ui::settings(&self.stored.settings, &self.hotkey_errors));
    }

    fn send_history(&self) {
        match history::find(&self.db, &self.history, system::now()) {
            Ok(items) => self.tell(&to_ui::history(&items, &self.history)),
            Err(_) => system::log("no se pudo leer el historial"),
        }
    }

    /// Toda orden, venga de la interfaz o de un atajo, pasa por aquí.
    fn command(&mut self, command: Command) {
        let Some(command) = ads::filter(command, self.ad()) else {
            return;
        };
        let reachable = self.page_is_music && !self.page_failed;
        if let (Command::Open(path), false) = (&command, reachable) {
            // Sin puente al que pedírselo, por ejemplo tras cancelar el inicio de sesión.
            let _ = self.views.page.load_url(&format!("{MUSIC_ORIGIN}{path}"));
            return;
        }
        let empty = self.state.as_ref().is_none_or(|s| s.video_id.is_empty());
        if empty
            && reachable
            && self.last.is_some()
            && matches!(command, Command::Toggle | Command::Play)
        {
            // Sin nada cargado, reproducir es seguir donde se quedó.
            self.resume();
            return;
        }
        if let Command::Volume(value) = command {
            self.volume = Some((value, Instant::now()));
        }
        let script = format!(
            "window.__croon && window.__croon.cmd({});",
            command.to_json()
        );
        if reachable && self.views.page.evaluate_script(&script).is_err() {
            system::log("la página no recibe órdenes");
        }
    }

    fn hotkey(&mut self, id: u32) {
        let command = match self.hotkeys.action(id) {
            Some("toggle") => Command::Toggle,
            Some("next") => Command::Next,
            Some("prev") => Command::Prev,
            Some("like") => Command::Like,
            Some(action @ ("volumeUp" | "volumeDown")) => {
                let recent = self
                    .volume
                    .filter(|(_, at)| at.elapsed() < Duration::from_secs(1));
                let Some(current) = recent
                    .map(|v| v.0)
                    .or(self.state.as_ref().map(|s| s.volume))
                else {
                    return;
                };
                let step = if action == "volumeUp" {
                    VOLUME_STEP
                } else {
                    -VOLUME_STEP
                };
                Command::Volume((current + step).clamp(0.0, 100.0))
            }
            _ => return,
        };
        self.command(command);
    }

    /// Coloca la página oficial según la última petición y las reglas del plan.
    fn place_page(&mut self) {
        let size = self.window.inner_size();
        let minimized = size.width == 0 || size.height == 0;
        let scale = self.views.scale(&self.window);
        let zone = (size.width, size.height);
        // Un anuncio nunca queda oculto, diga lo que diga el plan. Si no se sabe, tampoco.
        let no_ad = self.state.as_ref().is_some_and(|s| s.ad == Some(false));
        let plan = if no_ad {
            self.plan.plan()
        } else {
            Plan::Unknown
        };
        if minimized {
            // Sin nadie mirando no hace falta dibujarla, con la misma regla que la oculta en Letra.
            if let Some(mut place) = self.placement {
                let visible = plan != Plan::Premium;
                if place.visible != visible && self.show_page(visible).is_ok() {
                    place.visible = visible;
                    self.placement = Some(place);
                }
            }
            return;
        }
        let mut request = self.layout;
        // Mientras la ventana cambia de tamaño tampoco se enseña: iría a tirones detrás de ella.
        if (self.mini || self.glide.is_some()) && self.page_may_hide() {
            request.visible = false;
        }
        let place = layout::place(request, self.last_visible, plan, scale, zone);
        if self.placement == Some(place) {
            self.fit_mini();
            return;
        }
        let bounds = Rect {
            position: PhysicalPosition::new(place.x, place.y).into(),
            size: PhysicalSize::new(place.w, place.h).into(),
        };
        let page = &self.views.page;
        if page
            .set_bounds(bounds)
            .and_then(|()| self.show_page(place.visible))
            .is_err()
        {
            system::log("no se pudo colocar la página");
            return;
        }
        self.placement = Some(place);
        self.fit_mini();
    }

    /// Oculta, la página sigue sonando, pero se le pide al motor que suelte la memoria que no usa.
    fn show_page(&self, visible: bool) -> wry::Result<()> {
        let page = &self.views.page;
        page.set_visible(visible)?;
        let level = if visible {
            MemoryUsageLevel::Normal
        } else {
            MemoryUsageLevel::Low
        };
        if page.set_memory_usage_level(level).is_err() {
            system::log("no se pudo ajustar la memoria de la página");
        }
        Ok(())
    }

    /// La página puede faltar: Premium confirmado, sin anuncio y con el puente en marcha.
    fn page_may_hide(&self) -> bool {
        self.plan.plan() == Plan::Premium
            && self.state.as_ref().is_some_and(|s| s.ad == Some(false))
            && self.bridge.as_ref().is_some_and(|b| b.0)
    }

    fn hwnd(&self) -> HWND {
        HWND(self.window.hwnd() as _)
    }

    /// Dónde está la ventana o, si va de camino, dónde va a quedar.
    fn settled_area(&self) -> Option<Area> {
        match &self.glide {
            Some(glide) => Some(glide.to),
            None => system::window_area(self.hwnd()),
        }
    }

    fn tell_mini(&self) {
        self.tell(&to_ui::mini(self.mini, self.queue_shown, self.queue_up));
    }

    fn set_mini(&mut self, on: bool) {
        if on == self.mini {
            return;
        }
        // Guarda el sitio de la ventana que se deja.
        self.save_settings();
        self.mini = on;
        self.mini_size = None;
        self.mini_shift = (0, 0);
        self.queue_open = false;
        self.queue_shown = false;
        self.tell_mini();
        let hwnd = self.hwnd();
        let window = &self.window;
        if on {
            let before = system::window_area(hwnd).filter(|_| window.is_maximized());
            if let Some(before) = before {
                // Deja de estar maximizada sin que se note, y encoge desde donde estaba.
                system::window_transitions(hwnd, false);
                window.set_maximized(false);
                system::move_window(hwnd, before);
                system::window_transitions(hwnd, true);
            }
            window.set_min_inner_size(None::<LogicalSize<f64>>);
        }
        window.set_resizable(!on);
        window.set_maximizable(!on);
        window.set_always_on_top(on && self.stored.settings.pin);
        if on {
            self.fit_mini();
        } else if let Some(screen) = Screen::of_window(hwnd) {
            // Ni el tamaño ni el sitio de antes: podrían quedar fuera de esta pantalla.
            let frame = system::frame_size(hwnd, screen.dpi);
            self.glide_to(layout::standard(screen.work, screen.scale(), frame));
        }
        self.place_page();
    }

    fn set_queue(&mut self, on: bool) {
        if !self.mini || on == self.queue_open {
            return;
        }
        self.queue_open = on;
        self.fit_mini();
        if self.glide.is_none() {
            self.landed();
        }
    }

    /// Da a la ventana mini el tamaño que toca. Si al crecer no cabe, se corre, y luego vuelve.
    fn fit_mini(&mut self) {
        if !self.mini {
            return;
        }
        let (page, lyrics) = (!self.page_may_hide(), self.stored.settings.lyrics);
        let size = layout::mini_size(page, lyrics, self.queue_open);
        if self.mini_size == Some(size) {
            return;
        }
        let before = self.mini_size.replace(size);
        let folded = layout::mini_size(page, lyrics, false);
        let Some(to) = self.mini_area(before.is_none(), size, folded) else {
            return;
        };
        if self.queue_open && !self.queue_shown {
            self.queue_shown = true;
            self.tell_mini();
        }
        // Un anuncio se enseña en el acto, sin animación.
        if before.is_none_or(|before| before.0 == size.0) {
            self.glide_to(to);
        } else {
            self.glide = None;
            system::move_window(self.hwnd(), to);
            self.landed();
        }
    }

    /// Zona de la ventana mini con ese tamaño, entera en la pantalla. Apunta cuánto se corrió.
    /// La primera vez va a su último sitio o, si no lo tiene, abajo a la derecha.
    fn mini_area(&mut self, first: bool, size: (f64, f64), folded: (f64, f64)) -> Option<Area> {
        let hwnd = self.hwnd();
        let outer = |size: (f64, f64), screen: Screen| {
            let frame = system::frame_size(hwnd, screen.dpi);
            let physical = |n: f64| (n * screen.scale()).round() as i32;
            (physical(size.0) + frame.0, physical(size.1) + frame.1)
        };
        let corner = if first {
            self.stored.mini
        } else {
            let at = self.settled_area()?;
            Some((at.x + self.mini_shift.0, at.y + self.mini_shift.1))
        };
        let screen = match corner {
            Some((x, y)) => Screen::at(Area {
                x,
                y,
                w: folded.0 as i32,
                h: folded.1 as i32,
            }),
            None => Screen::of_window(hwnd),
        }?;
        let work = screen.work;
        let (w, h) = outer(folded, screen);
        let (x, y) = corner.unwrap_or((work.x + work.w - w - 16, work.y + work.h - h - 16));
        let (area, up) = if size == folded {
            (Area { x, y, w, h }, self.queue_up)
        } else {
            layout::unfold(Area { x, y, w, h }, outer(size, screen).1, work)
        };
        self.queue_up = up;
        let fitted = layout::inside(area, work);
        self.mini_shift = (x - fitted.0, y - fitted.1);
        Some(Area {
            x: fitted.0,
            y: fitted.1,
            ..area
        })
    }

    /// Lleva la ventana poco a poco. Lo hace aunque Windows tenga apagadas las animaciones: es breve,
    /// solo ocurre al pulsar un botón y el dueño la pidió con ellas apagadas.
    fn glide_to(&mut self, to: Area) {
        let from = system::window_area(self.hwnd());
        let Some(from) =
            from.filter(|from| *from != to && !self.ui_asleep && self.window.is_visible())
        else {
            self.glide = None;
            system::move_window(self.hwnd(), to);
            self.landed();
            return;
        };
        let start = Instant::now();
        let (inner, outer) = (self.window.inner_size(), self.window.outer_size());
        let inside =
            |len: i32, inner: u32, outer: u32| (len - (outer as i32 - inner as i32)).max(1) as u32;
        // Al recoger la cola, la interfaz la sigue enseñando hasta el final.
        let folding = self.mini && self.queue_shown && !self.queue_open;
        let h = if folding { from.h.max(to.h) } else { to.h };
        self.glide = Some(Glide {
            from,
            to,
            start,
            ui: PhysicalSize::new(
                inside(to.w, inner.width, outer.width),
                inside(h, inner.height, outer.height),
            ),
            from_below: self.mini && self.queue_shown && self.queue_up,
        });
        self.place_ui();
        let (proxy, waiting) = (self.proxy.clone(), self.frame_waiting.clone());
        system::each_frame(move || {
            if !waiting.swap(true, Ordering::Relaxed) && proxy.send_event(Event::Frame).is_err() {
                return false;
            }
            start.elapsed() < GLIDE_END
        });
    }

    fn glide_step(&mut self) {
        // Minimizada no se puede mover: se termina al volver.
        if self.ui_asleep {
            return;
        }
        let Some(glide) = &self.glide else {
            return;
        };
        let elapsed = glide.start.elapsed();
        let t = elapsed.as_secs_f64() / GLIDE.as_secs_f64();
        let next = layout::between(glide.from, glide.to, t);
        if system::window_area(self.hwnd()) != Some(next) {
            system::move_window(self.hwnd(), next);
        }
        if elapsed >= GLIDE_END {
            self.glide = None;
            self.landed();
        }
    }

    /// La interfaz ocupa la ventana o, si esta va de camino, lo que ocupará al llegar.
    fn place_ui(&mut self) {
        let window = self.window.inner_size();
        let (y, size) = match &self.glide {
            Some(glide) if glide.from_below => {
                (window.height as i32 - glide.ui.height as i32, glide.ui)
            }
            Some(glide) => (0, glide.ui),
            None => (0, window),
        };
        if self.ui_place == Some((y, size)) {
            return;
        }
        let bounds = Rect {
            position: PhysicalPosition::new(0, y).into(),
            size: size.into(),
        };
        if self.views.ui.set_bounds(bounds).is_ok() {
            self.ui_place = Some((y, size));
        }
    }

    /// La ventana ya tiene su tamaño.
    fn landed(&mut self) {
        self.place_ui();
        if self.mini {
            if self.queue_shown != self.queue_open {
                self.queue_shown = self.queue_open;
                self.tell_mini();
            }
        } else {
            // En una pantalla muy pequeña el mínimo de siempre no cabría.
            let now: LogicalSize<f64> = self
                .window
                .inner_size()
                .to_logical(self.window.scale_factor());
            self.window.set_min_inner_size(Some(LogicalSize::new(
                MIN_WINDOW.width.min(now.width),
                MIN_WINDOW.height.min(now.height),
            )));
        }
        self.place_page();
    }

    pub fn resized(&mut self) {
        let size = self.window.inner_size();
        let minimized = size.width == 0 || size.height == 0;
        if !minimized {
            system::leave_tray(self.hwnd());
        }
        if minimized != self.ui_asleep {
            // WebView2 no se entera de que se minimiza la ventana. La interfaz deja así de animar,
            // y `place_page` decide sobre la página oficial.
            self.ui_asleep = minimized;
            let _ = self.views.ui.set_visible(!minimized);
            let _ = self.views.ui.set_memory_usage_level(if minimized {
                MemoryUsageLevel::Low
            } else {
                MemoryUsageLevel::Normal
            });
            if !minimized && self.ui_ready {
                self.refresh_ui();
                self.send_history();
            }
            if !minimized {
                self.glide_step();
                // Recién abierta, la barra espaciadora pausa sin tener que hacer clic antes. Solo
                // un inicio de sesión a medias conserva el teclado.
                self.page_has_keyboard &= !self.page_is_music;
                self.take_keyboard();
            }
        }
        if minimized {
            self.place_page();
            return;
        }
        self.place_ui();
        self.place_page();
    }

    /// Windows da el teclado a la ventana, pero lo usan las vistas de dentro: se pasa a la que lo
    /// tenía, o a la interfaz.
    pub fn take_keyboard(&self) {
        // Al volver de minimizada, este aviso puede llegar antes que el del tamaño.
        if self.ui_asleep || !system::in_front(self.hwnd()) {
            return;
        }
        let shown = self.placement.is_some_and(|p| p.visible);
        let view = if self.page_has_keyboard && shown {
            &self.views.page
        } else {
            &self.views.ui
        };
        let _ = view.focus();
    }

    pub fn sign_in_window(&self) -> WindowId {
        self.views.sign_in.id()
    }

    pub fn save_settings(&mut self) {
        if self.mini {
            // Minimizada, Windows la coloca fuera de la pantalla: ese sitio no vale.
            if let (Some(at), false) = (self.settled_area(), self.ui_asleep) {
                self.stored.mini = Some((at.x + self.mini_shift.0, at.y + self.mini_shift.1));
            }
        } else if self.glide.is_none() {
            if let Some(place) = system::window_place(self.hwnd()) {
                self.stored.window = Some(place);
            }
        }
        if settings::save(&self.settings_path, &self.stored).is_err() {
            system::log("no se pudieron guardar los ajustes");
        }
    }
}

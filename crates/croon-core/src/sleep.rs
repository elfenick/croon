//! Temporizador para dormir: a una hora, o al terminar la canción que suene.

use crate::messages::PlayerState;
use serde_json::{json, Value};

/// Se pausa un poco antes del final, para que la siguiente no llegue a empezar.
const BEFORE_END: f64 = 0.7;
/// Cuánto se espera a que la página se pause antes de pedírselo otra vez.
const AGAIN: f64 = 2.0;
pub const MAX_MINUTES: u32 = 600;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Request {
    Off,
    Minutes(u32),
    SongEnd,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Mode {
    /// En el reloj monótono de la app, en segundos.
    At(f64),
    SongEnd,
    /// Ya se ha pedido la pausa. Si la página no la hace, porque justo empezaba un anuncio, se
    /// repite a esta hora.
    Pausing(f64),
}

#[derive(Debug, Default)]
pub struct Timer {
    mode: Option<Mode>,
    /// Cuándo termina la canción, si se sabe.
    end: Option<f64>,
    /// Hay un anuncio, o puede haberlo: no se corta, se espera a que termine.
    ad: bool,
    playing: bool,
}

impl Timer {
    pub fn set(&mut self, request: Request, clock: f64) {
        self.end = None;
        self.mode = match request {
            Request::Off => None,
            Request::Minutes(n) => {
                Some(Mode::At(clock + f64::from(n.clamp(1, MAX_MINUTES)) * 60.0))
            }
            Request::SongEnd => Some(Mode::SongEnd),
        };
    }

    pub fn see(&mut self, state: Option<&PlayerState>, clock: f64) {
        self.ad = state.is_some_and(|s| s.ad != Some(false));
        self.playing = state.is_some_and(|s| s.playing);
        if matches!(self.mode, Some(Mode::Pausing(_))) && !self.playing && !self.ad {
            self.mode = None;
        }
        self.end = state
            .filter(|s| s.ad == Some(false) && s.playing && s.duration > 0.0)
            .map(|s| clock + (s.duration - s.position - BEFORE_END).max(0.0));
    }

    /// Cuándo hay que mirar. Con un anuncio delante ya avisará el siguiente estado.
    pub fn due(&self) -> Option<f64> {
        match self.mode? {
            _ if self.ad => None,
            Mode::At(at) | Mode::Pausing(at) => Some(at),
            Mode::SongEnd => self.end,
        }
    }

    /// True cuando toca pausar.
    pub fn fire(&mut self, clock: f64) -> bool {
        let now = self.due().is_some_and(|at| at <= clock);
        if now {
            self.mode = self.playing.then_some(Mode::Pausing(clock + AGAIN));
        }
        now
    }

    pub fn to_json(&self, clock: f64) -> Value {
        match self.mode {
            None | Some(Mode::Pausing(_)) => json!({"type": "sleep", "kind": "off"}),
            Some(Mode::At(at)) => {
                json!({"type": "sleep", "kind": "time", "seconds": (at - clock).max(0.0).round()})
            }
            Some(Mode::SongEnd) => json!({"type": "sleep", "kind": "song"}),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn song(position: f64, ad: Option<bool>, playing: bool) -> PlayerState {
        PlayerState {
            video_id: "a".into(),
            duration: 200.0,
            position,
            playing,
            ad,
            ..Default::default()
        }
    }

    #[test]
    fn stops_at_the_time_and_only_once() {
        let mut t = Timer::default();
        assert!(!t.fire(1e9));
        t.set(Request::Minutes(30), 100.0);
        assert_eq!(t.due(), Some(1900.0));
        assert_eq!(t.to_json(1000.0)["seconds"], 900.0);
        assert!(!t.fire(1899.0) && t.fire(1900.0) && !t.fire(1901.0));
        t.set(Request::Minutes(30), 0.0);
        t.set(Request::Off, 1.0);
        assert!(!t.fire(1e9));
    }

    #[test]
    fn an_ad_is_never_cut() {
        for ad in [Some(true), None] {
            let mut t = Timer::default();
            t.set(Request::Minutes(1), 0.0);
            t.see(Some(&song(0.0, ad, true)), 59.0);
            assert_eq!(t.due(), None);
            assert!(!t.fire(100.0));
            t.see(Some(&song(0.0, Some(false), true)), 101.0);
            assert!(t.fire(101.0));
        }
    }

    #[test]
    fn insists_if_an_ad_got_in_the_way() {
        let mut t = Timer::default();
        t.see(Some(&song(50.0, Some(false), true)), 0.0);
        t.set(Request::Minutes(1), 0.0);
        assert!(t.fire(60.0));
        assert_eq!(t.to_json(60.0)["kind"], "off");
        t.see(Some(&song(0.0, Some(true), true)), 60.5);
        assert!(!t.fire(70.0));
        t.see(Some(&song(1.0, Some(false), true)), 80.0);
        assert!(t.fire(80.0) && !t.fire(80.5));
        t.see(Some(&song(1.0, Some(false), false)), 81.0);
        assert!(!t.fire(1e9));
    }

    #[test]
    fn stops_just_before_the_song_ends() {
        let mut t = Timer::default();
        t.set(Request::SongEnd, 0.0);
        assert_eq!(t.due(), None);
        t.see(Some(&song(50.0, Some(false), true)), 10.0);
        assert!((t.due().unwrap() - 159.3).abs() < 1e-6);
        // En pausa no corre; al saltar se vuelve a calcular.
        t.see(Some(&song(60.0, Some(false), false)), 20.0);
        assert_eq!(t.due(), None);
        t.see(Some(&song(199.9, Some(false), true)), 30.0);
        assert!(t.fire(30.0));
    }
}

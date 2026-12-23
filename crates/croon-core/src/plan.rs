//! Detección del plan de la cuenta. Lo dudoso nunca es Premium.

use crate::messages::PlayerState;

/// Canciones distintas seguidas sin formato alto que desmienten un Premium confirmado.
const TRACKS_TO_DEMOTE: usize = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Plan {
    Premium,
    Free,
    #[default]
    Unknown,
    SignedOut,
}

impl Plan {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Premium => "premium",
            Self::Free => "free",
            Self::Unknown => "unknown",
            Self::SignedOut => "signedOut",
        }
    }
}

/// El plan y las pruebas en contra. Una sola canción sin formato alto (un vídeo, una subida
/// de un usuario) no quita un Premium ya confirmado.
#[derive(Debug, Default)]
pub struct PlanTracker {
    plan: Plan,
    without_high: Vec<String>,
    /// Ha salido un anuncio: canciones distintas con formato alto desde entonces.
    after_ad: Option<Vec<String>>,
    /// Las canciones desmintieron lo que la página dice de la suscripción.
    denied: bool,
}

impl PlanTracker {
    pub fn plan(&self) -> Plan {
        self.plan
    }

    /// La cuenta puede haber cambiado: se vuelve a empezar.
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    /// `seen`: la última vez era Premium. Hace falta lo mismo para desmentirlo que si ya se
    /// hubiera confirmado hoy; mientras tanto el plan es `Unknown`.
    pub fn update(&mut self, state: &PlayerState, seen: bool) -> Plan {
        let high = state.premium_formats == Some(true) || matches!(state.itag, Some(141 | 774));
        let confirmed = self.plan == Plan::Premium;
        self.plan = if state.signed_in == Some(false) {
            self.after_ad = None;
            self.denied = false;
            Plan::SignedOut
        } else if state.ad == Some(true) {
            // Con Premium no hay anuncios.
            if confirmed || state.signed_in == Some(true) {
                self.after_ad = Some(Vec::new());
                Plan::Free
            } else {
                Plan::Unknown
            }
        } else if let Some(tracks) = &mut self.after_ad {
            if high && !state.video_id.is_empty() && !tracks.contains(&state.video_id) {
                tracks.push(state.video_id.clone());
            }
            if tracks.len() < TRACKS_TO_DEMOTE {
                Plan::Free
            } else {
                self.after_ad = None;
                Plan::Premium
            }
        } else if high {
            self.denied = false;
            Plan::Premium
        } else if state.subscriber == Some(true)
            && state.signed_in == Some(true)
            && state.premium_formats.is_none()
            && !self.denied
        {
            // Aún no hay canción que lo confirme. No borra las pruebas en contra.
            self.plan = Plan::Premium;
            return self.plan;
        } else if confirmed
            || (seen
                && state.subscriber != Some(false)
                && (state.signed_in, state.premium_formats) == (Some(true), Some(false)))
        {
            if state.premium_formats == Some(false)
                && !state.video_id.is_empty()
                && !self.without_high.contains(&state.video_id)
            {
                self.without_high.push(state.video_id.clone());
            }
            if self.without_high.len() < TRACKS_TO_DEMOTE {
                if !confirmed {
                    self.plan = Plan::Unknown;
                }
                return self.plan;
            }
            self.denied = true;
            Plan::Free
        } else if self.plan == Plan::Free && state.premium_formats.is_none() {
            // Entre canción y canción falta el dato un momento.
            Plan::Free
        } else if (state.signed_in, state.premium_formats) == (Some(true), Some(false)) {
            Plan::Free
        } else {
            Plan::Unknown
        };
        self.without_high.clear();
        self.plan
    }
}

/// Si la página puede llevar el aspecto de Croon, que oculta sus barras: con cualquier cuenta
/// o sin ella, pero nunca con un anuncio, ni si no se sabe.
pub fn may_dress(state: &PlayerState) -> bool {
    state.ad == Some(false)
}

/// Si se puede pedir la canción en lugar del vídeo. `seen`: la última vez era Premium; vale
/// mientras nada lo desmienta.
pub fn may_prefer_songs(plan: Plan, seen: bool, state: &PlayerState) -> bool {
    state.ad == Some(false)
        && match plan {
            Plan::Premium => true,
            Plan::Unknown => seen && state.signed_in == Some(true),
            Plan::Free | Plan::SignedOut => false,
        }
}

/// Lo que se recuerda para el próximo arranque.
pub fn remember(plan: Plan, seen: bool) -> bool {
    match plan {
        Plan::Premium => true,
        Plan::Unknown => seen,
        Plan::Free | Plan::SignedOut => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn songs_are_only_asked_for_without_ads_and_with_premium() {
        let with = |ad, signed_in| PlayerState {
            ad,
            signed_in,
            ..Default::default()
        };
        let clear = with(Some(false), Some(true));
        assert!(may_prefer_songs(Plan::Premium, false, &clear));
        assert!(may_prefer_songs(Plan::Unknown, true, &clear));
        assert!(!may_prefer_songs(Plan::Unknown, false, &clear));
        assert!(!may_prefer_songs(
            Plan::Unknown,
            true,
            &with(Some(false), None)
        ));
        for plan in [Plan::Free, Plan::SignedOut] {
            assert!(!may_prefer_songs(plan, true, &clear) && !remember(plan, true));
        }
        for ad in [None, Some(true)] {
            assert!(!may_prefer_songs(
                Plan::Premium,
                true,
                &with(ad, Some(true))
            ));
        }
        assert!(remember(Plan::Premium, false) && remember(Plan::Unknown, true));
    }

    #[test]
    fn every_account_gets_one_player_except_during_ads() {
        let with = |ad, signed_in| PlayerState {
            ad,
            signed_in,
            ..Default::default()
        };
        for signed_in in [Some(true), Some(false), None] {
            assert!(may_dress(&with(Some(false), signed_in)));
            for ad in [None, Some(true)] {
                assert!(!may_dress(&with(ad, signed_in)));
            }
        }
    }

    fn s(signed: Option<bool>, formats: Option<bool>, itag: Option<i64>) -> PlayerState {
        PlayerState {
            video_id: "a".into(),
            signed_in: signed,
            premium_formats: formats,
            itag,
            ..Default::default()
        }
    }

    fn track(id: &str, formats: Option<bool>) -> PlayerState {
        PlayerState {
            video_id: id.into(),
            ..s(Some(true), formats, None)
        }
    }

    fn first(state: &PlayerState) -> Plan {
        PlanTracker::default().update(state, false)
    }

    fn premium() -> PlanTracker {
        let mut t = PlanTracker::default();
        assert_eq!(t.update(&track("p", Some(true)), false), Plan::Premium);
        t
    }

    #[test]
    fn premium_needs_formats_or_itag() {
        assert_eq!(first(&s(Some(true), Some(true), None)), Plan::Premium);
        assert_eq!(first(&s(Some(true), None, Some(141))), Plan::Premium);
        assert_eq!(first(&s(Some(true), Some(false), Some(774))), Plan::Premium);
        assert_eq!(first(&s(Some(true), None, Some(251))), Plan::Unknown);
    }

    #[test]
    fn an_unconfirmed_account_is_not_premium() {
        assert_eq!(first(&s(Some(true), Some(false), Some(251))), Plan::Free);
        assert_eq!(first(&s(Some(false), Some(true), None)), Plan::SignedOut);
        assert_eq!(first(&s(None, Some(false), None)), Plan::Unknown);
        assert_eq!(first(&s(None, None, None)), Plan::Unknown);
    }

    #[test]
    fn missing_values_and_one_or_two_tracks_keep_premium() {
        let mut t = premium();
        for state in [
            s(None, None, None),
            track("a", None),
            track("a", Some(false)),
            track("a", Some(false)),
            track("b", Some(false)),
            track("a", Some(false)),
        ] {
            assert_eq!(t.update(&state, false), Plan::Premium);
        }
    }

    #[test]
    fn three_different_consecutive_tracks_demote() {
        let mut t = premium();
        t.update(&track("a", Some(false)), false);
        t.update(&track("b", Some(false)), false);
        assert_eq!(t.update(&track("c", Some(false)), false), Plan::Free);
    }

    #[test]
    fn a_remembered_premium_survives_a_video_but_not_three() {
        let mut t = PlanTracker::default();
        for id in ["a", "a", "b"] {
            assert_eq!(t.update(&track(id, Some(false)), true), Plan::Unknown);
        }
        assert_eq!(t.update(&track("c", Some(false)), true), Plan::Free);
        let mut t = PlanTracker::default();
        t.update(&track("a", Some(false)), true);
        assert_eq!(t.update(&track("p", Some(true)), true), Plan::Premium);
    }

    #[test]
    fn a_high_quality_track_restarts_the_count() {
        let mut t = premium();
        t.update(&track("a", Some(false)), false);
        t.update(&track("b", Some(false)), false);
        t.update(&track("p", Some(true)), false);
        t.update(&track("c", Some(false)), false);
        assert_eq!(t.update(&track("d", Some(false)), false), Plan::Premium);
        assert_eq!(t.update(&track("e", Some(false)), false), Plan::Free);
    }

    fn member(id: &str, subscriber: Option<bool>, formats: Option<bool>) -> PlayerState {
        PlayerState {
            subscriber,
            ..track(id, formats)
        }
    }

    #[test]
    fn the_page_says_whether_the_account_pays() {
        assert_eq!(first(&member("a", Some(true), None)), Plan::Premium);
        assert_eq!(first(&member("a", Some(false), None)), Plan::Unknown);
        // Con lo recordado de otra cuenta no hacen falta tres canciones para saber que es gratuita.
        let mut t = PlanTracker::default();
        assert_eq!(
            t.update(&member("a", Some(false), Some(false)), true),
            Plan::Free
        );
        // Si las canciones desmienten lo que dice la página, no va y viene.
        let mut t = PlanTracker::default();
        t.update(&member("a", Some(true), None), false);
        for id in ["a", "b", "c", "d"] {
            t.update(&member(id, Some(true), Some(false)), false);
        }
        assert_eq!(t.update(&member("e", Some(true), None), false), Plan::Free);
        assert_eq!(
            t.update(&member("p", Some(true), Some(true)), false),
            Plan::Premium
        );
    }

    #[test]
    fn after_an_ad_one_good_track_is_not_enough() {
        let mut t = premium();
        t.update(
            &PlayerState {
                ad: Some(true),
                ..track("a", None)
            },
            false,
        );
        for id in ["b", "b", "c"] {
            assert_eq!(
                t.update(&member(id, Some(true), Some(true)), false),
                Plan::Free
            );
        }
        assert_eq!(t.update(&track("d", Some(true)), false), Plan::Premium);
    }

    #[test]
    fn an_ad_or_signing_out_demotes_at_once() {
        let mut t = premium();
        let ad = PlayerState {
            ad: Some(true),
            ..track("a", Some(true))
        };
        assert_eq!(t.update(&ad, false), Plan::Free);
        let mut t = premium();
        assert_eq!(
            t.update(&s(Some(false), None, None), false),
            Plan::SignedOut
        );
        assert_eq!(t.update(&track("a", None), false), Plan::Unknown);
        let mut t = premium();
        t.reset();
        assert_eq!(t.plan(), Plan::Unknown);
    }
}

//! Durante un anuncio no se salta, corta ni silencia nada. Si no se sabe, cuenta como anuncio.

use crate::messages::Command;

/// La orden que se puede ejecutar, o None si saltaría un anuncio. `ad` es None si no se sabe.
pub fn filter(command: Command, ad: Option<bool>) -> Option<Command> {
    if ad == Some(false) {
        return Some(command);
    }
    match command {
        // «No me gusta» puede pasar a la siguiente canción.
        Command::Next
        | Command::Prev
        | Command::Seek(_)
        | Command::Dislike
        | Command::Jump { .. } => None,
        Command::Open(path) if path.split(['?', '#']).next() == Some("/watch") => None,
        Command::Mute(true) | Command::SleepPause => None,
        Command::Volume(value) => Some(Command::Volume(value.max(1.0))),
        other => Some(other),
    }
}

/// Lo que se sabe de la página cuando alguien quiere volver a cargarla.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PageStatus {
    /// Está en music.youtube.com.
    pub music: bool,
    /// No llegó a cargarse.
    pub failed: bool,
    pub bridge_ok: bool,
    /// None: el puente no ha contado nada. Some(None): lo ha hecho, pero no sabe si hay anuncio.
    pub ad: Option<Option<bool>>,
    pub audible: bool,
}

/// Si se puede cargar de nuevo YouTube Music sin cortar un anuncio ni la música.
/// `auto`: nadie lo ha pedido, solo ha vuelto la conexión.
pub fn may_reload(page: PageStatus, auto: bool) -> bool {
    if page.failed {
        return true;
    }
    if auto && (page.bridge_ok || !page.music) {
        return false;
    }
    !page.music || (!page.audible && matches!(page.ad, None | Some(Some(false))))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_is_skipped_during_an_ad_or_in_doubt() {
        let watch = Command::Open("/watch?v=a".into());
        for c in [
            Command::Next,
            Command::Prev,
            Command::Seek(9.0),
            Command::Dislike,
            Command::Jump {
                index: 2,
                id: "a".into(),
            },
            watch,
        ] {
            assert_eq!(filter(c.clone(), Some(true)), None);
            assert_eq!(filter(c.clone(), None), None);
            assert_eq!(filter(c.clone(), Some(false)), Some(c));
        }
        for c in [
            Command::Toggle,
            Command::Pause,
            Command::Volume(5.0),
            Command::Like,
            Command::Open("/search?q=/watch".into()),
        ] {
            assert_eq!(filter(c.clone(), Some(true)), Some(c));
        }
    }

    #[test]
    fn an_ad_is_never_silenced() {
        for ad in [Some(true), None] {
            for value in [0.0, 0.4] {
                assert_eq!(
                    filter(Command::Volume(value), ad),
                    Some(Command::Volume(1.0))
                );
            }
            assert_eq!(filter(Command::Mute(true), ad), None);
            assert_eq!(filter(Command::SleepPause, ad), None);
            assert_eq!(filter(Command::Mute(false), ad), Some(Command::Mute(false)));
        }
        assert_eq!(
            filter(Command::Volume(0.0), Some(false)),
            Some(Command::Volume(0.0))
        );
    }

    #[test]
    fn reloading_never_cuts_an_ad_or_music() {
        let page = PageStatus {
            music: true,
            failed: false,
            bridge_ok: false,
            ad: None,
            audible: false,
        };
        assert!(may_reload(page, true) && may_reload(page, false));
        for blocked in [
            PageStatus {
                audible: true,
                ..page
            },
            PageStatus {
                ad: Some(Some(true)),
                ..page
            },
            PageStatus {
                ad: Some(None),
                ..page
            },
        ] {
            assert!(!may_reload(blocked, false) && !may_reload(blocked, true));
        }
        let working = PageStatus {
            bridge_ok: true,
            ..page
        };
        assert!(!may_reload(working, true) && may_reload(working, false));
        let away = PageStatus {
            music: false,
            ..page
        };
        assert!(!may_reload(away, true) && may_reload(away, false));
        assert!(may_reload(
            PageStatus {
                failed: true,
                ..away
            },
            true
        ));
    }
}

//! Los controles multimedia de Windows a nombre de Croon, no del motor web.
//! Los usan las teclas multimedia, el panel de sonido y programas de mando a distancia.

use crate::Event;
use croon_core::messages::{Command, PlayerState};
use tao::event_loop::EventLoopProxy;
use windows::{
    core::{factory, HSTRING},
    Foundation::{TimeSpan, TypedEventHandler, Uri},
    Media::{
        MediaPlaybackStatus, MediaPlaybackType, PlaybackPositionChangeRequestedEventArgs,
        SystemMediaTransportControls, SystemMediaTransportControlsButton as Button,
        SystemMediaTransportControlsButtonPressedEventArgs,
        SystemMediaTransportControlsTimelineProperties,
    },
    Storage::Streams::RandomAccessStreamReference,
    Win32::{Foundation::HWND, System::WinRT::ISystemMediaTransportControlsInterop},
};

/// Windows calcula solo la posición entre dos avisos.
const TIMELINE_STEP: f64 = 5.0;

pub struct Media {
    controls: SystemMediaTransportControls,
    /// Canción, título, artista, portada y anuncio que ya se enseñan.
    shown: Option<(String, String, String, String, bool)>,
    /// Posición, duración y si sonaba en el último aviso.
    timeline: Option<(f64, f64, bool)>,
}

fn span(seconds: f64) -> TimeSpan {
    TimeSpan {
        Duration: (seconds * 10_000_000.0) as i64,
    }
}

/// Las portadas vienen de Google. Windows no debe pedir nada a ningún otro sitio.
fn trusted_art(url: &str) -> bool {
    let Some(rest) = url.strip_prefix("https://") else {
        return false;
    };
    let host = rest.split(['/', '?', '#']).next().unwrap_or("");
    [".googleusercontent.com", ".ytimg.com", ".ggpht.com"]
        .iter()
        .any(|domain| host.ends_with(domain))
}

impl Media {
    pub fn new(window: HWND, proxy: &EventLoopProxy<Event>) -> windows::core::Result<Self> {
        let interop =
            factory::<SystemMediaTransportControls, ISystemMediaTransportControlsInterop>()?;
        let controls: SystemMediaTransportControls = unsafe { interop.GetForWindow(window)? };
        controls.SetIsPlayEnabled(true)?;
        controls.SetIsPauseEnabled(true)?;
        let presses = proxy.clone();
        controls.ButtonPressed(&TypedEventHandler::<
            SystemMediaTransportControls,
            SystemMediaTransportControlsButtonPressedEventArgs,
        >::new(move |_, args| {
            let Some(args) = args.as_ref() else {
                return Ok(());
            };
            let command = match args.Button()? {
                Button::Play => Command::Play,
                Button::Pause | Button::Stop => Command::Pause,
                Button::Next => Command::Next,
                Button::Previous => Command::Prev,
                _ => return Ok(()),
            };
            let _ = presses.send_event(Event::Media(command));
            Ok(())
        }))?;
        let jumps = proxy.clone();
        controls.PlaybackPositionChangeRequested(&TypedEventHandler::<
            SystemMediaTransportControls,
            PlaybackPositionChangeRequestedEventArgs,
        >::new(move |_, args| {
            if let Some(args) = args.as_ref() {
                let seconds = args.RequestedPlaybackPosition()?.Duration as f64 / 10_000_000.0;
                let _ = jumps.send_event(Event::Media(Command::Seek(seconds.max(0.0))));
            }
            Ok(())
        }))?;
        controls.SetIsEnabled(false)?;
        Ok(Self {
            controls,
            shown: None,
            timeline: None,
        })
    }

    /// Sin canción, o fuera de YouTube Music, Croon no ocupa los controles.
    pub fn clear(&mut self) {
        self.shown = None;
        self.timeline = None;
        let _ = self.controls.SetIsEnabled(false);
    }

    pub fn update(&mut self, state: &PlayerState) {
        if state.video_id.is_empty() {
            self.clear();
        } else {
            let _ = self.show(state);
        }
    }

    fn show(&mut self, state: &PlayerState) -> windows::core::Result<()> {
        let clear = state.ad == Some(false);
        let song = (
            state.video_id.clone(),
            state.title.clone(),
            state.artist.clone(),
            state.art_url.clone(),
            clear,
        );
        if self.shown.as_ref() != Some(&song) {
            let new_song = self
                .shown
                .as_ref()
                .is_none_or(|old| old.0 != song.0 || old.4 != clear);
            self.controls.SetIsEnabled(true)?;
            // Durante un anuncio, o si no se sabe, no se puede saltar.
            self.controls.SetIsNextEnabled(clear)?;
            self.controls.SetIsPreviousEnabled(clear)?;
            let display = self.controls.DisplayUpdater()?;
            display.ClearAll()?;
            display.SetType(MediaPlaybackType::Music)?;
            let text = display.MusicProperties()?;
            if state.ad == Some(true) {
                text.SetTitle(&HSTRING::from("Anuncio"))?;
            } else {
                text.SetTitle(&HSTRING::from(&state.title))?;
                text.SetArtist(&HSTRING::from(&state.artist))?;
                if trusted_art(&state.art_url) {
                    if let Ok(uri) = Uri::CreateUri(&HSTRING::from(&state.art_url)) {
                        display.SetThumbnail(&RandomAccessStreamReference::CreateFromUri(&uri)?)?;
                    }
                }
            }
            display.Update()?;
            self.shown = Some(song);
            if new_song {
                self.timeline = None;
            }
        }
        let moved = self.timeline.is_none_or(|(position, duration, playing)| {
            duration != state.duration
                || playing != state.playing
                || state.position < position
                || state.position - position >= TIMELINE_STEP
        });
        if moved {
            self.controls.SetPlaybackStatus(if state.playing {
                MediaPlaybackStatus::Playing
            } else {
                MediaPlaybackStatus::Paused
            })?;
            let length = if clear { state.duration } else { 0.0 };
            let timeline = SystemMediaTransportControlsTimelineProperties::new()?;
            timeline.SetStartTime(span(0.0))?;
            timeline.SetMinSeekTime(span(0.0))?;
            timeline.SetEndTime(span(length))?;
            timeline.SetMaxSeekTime(span(length))?;
            timeline.SetPosition(span(state.position.min(length)))?;
            self.controls.UpdateTimelineProperties(&timeline)?;
            self.timeline = Some((state.position, state.duration, state.playing));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn art_only_comes_from_google() {
        assert!(trusted_art("https://lh3.googleusercontent.com/a=w544"));
        assert!(trusted_art("https://i.ytimg.com/vi/a/b.jpg?x=1"));
        for bad in [
            "http://i.ytimg.com/a.jpg",
            "https://ytimg.com.evil.com/a.jpg",
            "https://evil.com/.ytimg.com",
            "https://evilytimg.com/a.jpg",
            "file:///c:/a.jpg",
            "",
        ] {
            assert!(!trusted_art(bad), "{bad}");
        }
    }
}

//! Atajos globales. Los que fallan se devuelven por nombre para avisar.

use croon_core::{
    hotkeys,
    settings::{HotkeyError, HotkeyReason, Hotkeys},
};
use global_hotkey::{
    hotkey::{Code, HotKey, Modifiers},
    GlobalHotKeyManager,
};

#[derive(Default)]
pub struct Registered {
    manager: Option<GlobalHotKeyManager>,
    active: Vec<(HotKey, &'static str)>,
}

impl Registered {
    pub fn new() -> Self {
        Self {
            manager: GlobalHotKeyManager::new().ok(),
            active: Vec::new(),
        }
    }

    pub fn clear(&mut self) {
        if let Some(manager) = &self.manager {
            for (hotkey, _) in self.active.drain(..) {
                let _ = manager.unregister(hotkey);
            }
        }
    }

    /// Sustituye todos los atajos. Un texto vacío desactiva la acción.
    pub fn apply(&mut self, wanted: &Hotkeys) -> Vec<HotkeyError> {
        self.clear();
        let mut errors = Vec::new();
        for (action, text) in wanted.entries() {
            if text.is_empty() {
                continue;
            }
            match self.register(action, text) {
                Ok(hotkey) => self.active.push((hotkey, action)),
                Err(reason) => errors.push(HotkeyError { action, reason }),
            }
        }
        errors
    }

    fn register(&self, action: &str, text: &str) -> Result<HotKey, HotkeyReason> {
        if hotkeys::parse(text).is_some_and(|h| h.steals_alt_gr()) {
            return Err(HotkeyReason::AltGr);
        }
        let hotkey = convert(text, action.starts_with("volume")).ok_or(HotkeyReason::Invalid)?;
        if self.active.iter().any(|(other, _)| *other == hotkey) {
            return Err(HotkeyReason::Repeated);
        }
        let manager = self.manager.as_ref().ok_or(HotkeyReason::InUse)?;
        manager.register(hotkey).map_err(|_| HotkeyReason::InUse)?;
        Ok(hotkey)
    }

    pub fn action(&self, id: u32) -> Option<&'static str> {
        self.active
            .iter()
            .find(|(h, _)| h.id() == id)
            .map(|(_, action)| *action)
    }
}

fn convert(text: &str, repeat: bool) -> Option<HotKey> {
    let parsed = hotkeys::parse(text)?;
    let mut modifiers = Modifiers::empty();
    modifiers.set(Modifiers::CONTROL, parsed.ctrl);
    modifiers.set(Modifiers::ALT, parsed.alt);
    modifiers.set(Modifiers::SHIFT, parsed.shift);
    modifiers.set(Modifiers::META, parsed.win);
    let code: Code = parsed.code.parse().ok()?;
    Some(HotKey::new_with_repeat(Some(modifiers), code, repeat))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_failure_says_why() {
        let wanted = |next: &str, prev: &str| Hotkeys {
            toggle: "Ctrl+Alt+Shift+F20".into(),
            next: next.into(),
            prev: prev.into(),
            volume_up: "Ctrl+Alt+Q".into(),
            volume_down: String::new(),
            like: String::new(),
        };
        let mut mine = Registered::new();
        let errors = mine.apply(&wanted("Ctrl+Boo", "Ctrl+Alt+Shift+F20"));
        let reasons: Vec<_> = errors.iter().map(|e| (e.action, e.reason)).collect();
        assert_eq!(
            reasons,
            [
                ("next", HotkeyReason::Invalid),
                ("prev", HotkeyReason::Repeated),
                ("volumeUp", HotkeyReason::AltGr)
            ]
        );
        // Otro dueño de la misma combinación, como sería otro programa.
        let errors = Registered::new().apply(&wanted("", ""));
        assert_eq!(errors[0].reason, HotkeyReason::InUse);
    }

    #[test]
    fn every_key_name_exists_in_the_library() {
        for key in [
            "F9",
            "F24",
            "K",
            "7",
            "Space",
            "Enter",
            "Tab",
            "Up",
            "Down",
            "Left",
            "Right",
            "Home",
            "End",
            "PageUp",
            "PageDown",
            "Insert",
            "Delete",
            "Comma",
            "Period",
            "Minus",
            "Equal",
            "NumpadAdd",
            "NumpadSubtract",
            "Numpad3",
            "MediaPlayPause",
            "MediaTrackNext",
            "MediaTrackPrevious",
            "MediaStop",
        ] {
            assert!(
                convert(&format!("Ctrl+Alt+{key}"), false).is_some(),
                "{key}"
            );
        }
    }
}

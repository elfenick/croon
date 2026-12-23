//! Lectura de atajos como "Ctrl+Alt+F9".

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Hotkey {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub win: bool,
    /// Nombre de tecla del estándar KeyboardEvent.code: F9, KeyA, Digit1, ArrowUp...
    pub code: String,
}

impl Hotkey {
    /// Ctrl+Alt equivale a AltGr, que con letras, números y signos escribe símbolos.
    pub fn steals_alt_gr(&self) -> bool {
        let types = self.code.starts_with("Key")
            || self.code.starts_with("Digit")
            || matches!(self.code.as_str(), "Comma" | "Period" | "Minus" | "Equal");
        self.ctrl && self.alt && !self.shift && types
    }
}

/// None si el atajo no es válido o robaría una tecla normal al resto de programas.
pub fn parse(text: &str) -> Option<Hotkey> {
    let mut hotkey = Hotkey::default();
    let mut parts: Vec<&str> = text.split('+').map(str::trim).collect();
    let key = parts.pop()?;
    for part in parts {
        let slot = match part.to_ascii_lowercase().as_str() {
            "ctrl" | "control" => &mut hotkey.ctrl,
            "alt" => &mut hotkey.alt,
            "shift" | "mayús" | "mayus" => &mut hotkey.shift,
            "win" | "meta" | "super" => &mut hotkey.win,
            _ => return None,
        };
        if std::mem::replace(slot, true) {
            return None;
        }
    }
    hotkey.code = code(key)?;
    let alone = hotkey.code.starts_with("Media")
        || (hotkey.code.starts_with('F') && hotkey.code[1..].parse::<u8>().is_ok());
    (alone || hotkey.ctrl || hotkey.alt || hotkey.win).then_some(hotkey)
}

fn code(key: &str) -> Option<String> {
    let lower = key.to_ascii_lowercase();
    let single = lower
        .strip_prefix("key")
        .or(lower.strip_prefix("digit"))
        .unwrap_or(&lower);
    if let [b] = single.as_bytes() {
        return match b {
            b'a'..=b'z' => Some(format!("Key{}", single.to_ascii_uppercase())),
            b'0'..=b'9' => Some(format!("Digit{single}")),
            _ => None,
        };
    }
    if let Some(n) = lower.strip_prefix('f').and_then(|n| n.parse::<u8>().ok()) {
        return (1..=24).contains(&n).then(|| format!("F{n}"));
    }
    let name = match lower.as_str() {
        "space" | "espacio" => "Space",
        "enter" => "Enter",
        "tab" => "Tab",
        "up" | "arrowup" => "ArrowUp",
        "down" | "arrowdown" => "ArrowDown",
        "left" | "arrowleft" => "ArrowLeft",
        "right" | "arrowright" => "ArrowRight",
        "home" => "Home",
        "end" => "End",
        "pageup" => "PageUp",
        "pagedown" => "PageDown",
        "insert" => "Insert",
        "delete" => "Delete",
        "comma" => "Comma",
        "period" => "Period",
        "minus" => "Minus",
        "equal" => "Equal",
        "numpadadd" => "NumpadAdd",
        "numpadsubtract" => "NumpadSubtract",
        "mediaplaypause" => "MediaPlayPause",
        "mediatracknext" => "MediaTrackNext",
        "mediatrackprevious" => "MediaTrackPrevious",
        "mediastop" => "MediaStop",
        other => {
            let digit = other
                .strip_prefix("numpad")?
                .parse::<u8>()
                .ok()
                .filter(|n| *n < 10)?;
            return Some(format!("Numpad{digit}"));
        }
    };
    Some(name.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_defaults() {
        let h = parse("Ctrl+Alt+F9").unwrap();
        assert!(h.ctrl && h.alt && !h.shift && !h.win);
        assert_eq!(h.code, "F9");
        for (_, text) in crate::settings::Hotkeys::default().entries() {
            assert!(parse(text).is_some(), "{text}");
        }
    }

    #[test]
    fn is_tolerant_with_case_and_spaces() {
        assert_eq!(parse(" ctrl + SHIFT + k ").unwrap().code, "KeyK");
        assert_eq!(parse("Win+1").unwrap().code, "Digit1");
        assert_eq!(parse("Alt+ArrowUp"), parse("alt+up"));
        assert_eq!(parse("Alt+KeyM"), parse("alt+m"));
        assert_eq!(parse("Ctrl+Numpad5").unwrap().code, "Numpad5");
        assert_eq!(parse("MediaPlayPause").unwrap().code, "MediaPlayPause");
    }

    #[test]
    fn alt_gr_is_left_for_typing() {
        for bad in [
            "Ctrl+Alt+Q",
            "Ctrl+Alt+2",
            "Ctrl+Alt+Minus",
            "Ctrl+Alt+Win+E",
        ] {
            assert!(parse(bad).unwrap().steals_alt_gr(), "{bad}");
        }
        for good in [
            "Ctrl+Alt+Shift+Q",
            "Ctrl+Alt+F9",
            "Ctrl+Shift+Q",
            "Alt+Q",
            "Ctrl+Alt+Up",
        ] {
            assert!(!parse(good).unwrap().steals_alt_gr(), "{good}");
        }
    }

    #[test]
    fn rejects_bad_or_greedy_hotkeys() {
        for bad in [
            "",
            "+",
            "Ctrl",
            "Ctrl+",
            "A",
            "Shift+A",
            "Space",
            "Ctrl+Ctrl+A",
            "Foo+A",
            "Ctrl+F25",
            "Ctrl+F0",
            "Ctrl+Boo",
            "Ctrl+ñ",
            "Ctrl+Numpad12",
        ] {
            assert_eq!(parse(bad), None, "{bad}");
        }
    }
}

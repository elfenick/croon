//! El idioma de la app. La interfaz lleva sus propios textos; aquí, los de Windows.

use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Language {
    #[default]
    English,
    Spanish,
}

impl Language {
    /// Lo que no se conoce es inglés.
    pub fn from_id(id: &str) -> Self {
        if id == "es" {
            Self::Spanish
        } else {
            Self::English
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            Self::English => "en",
            Self::Spanish => "es",
        }
    }
}

static SPANISH: AtomicBool = AtomicBool::new(false);

pub fn set(language: Language) {
    SPANISH.store(language == Language::Spanish, Ordering::Relaxed);
}

pub fn current() -> Language {
    if SPANISH.load(Ordering::Relaxed) {
        Language::Spanish
    } else {
        Language::English
    }
}

/// El texto en el idioma elegido.
pub fn say<'a>(english: &'a str, spanish: &'a str) -> &'a str {
    match current() {
        Language::English => english,
        Language::Spanish => spanish,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn english_unless_asked() {
        for id in ["", "fr", "ES", "en"] {
            assert_eq!(Language::from_id(id), Language::English);
        }
        assert_eq!(Language::from_id("es").id(), "es");
        assert_eq!(say("Quit", "Salir"), "Quit");
    }
}

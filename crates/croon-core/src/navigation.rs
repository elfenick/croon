//! A dónde puede ir la página oficial.

pub const MUSIC_ORIGIN: &str = "https://music.youtube.com";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Destination {
    /// Se abre dentro de Croon.
    Inside,
    /// Se abre en el navegador del usuario.
    Browser,
    /// No se abre.
    Blocked,
}

/// Separa esquema, servidor y ruta. None si hay usuario, puerto o caracteres raros.
fn split(url: &str) -> Option<(String, String, &str)> {
    if url
        .chars()
        .any(|c| c.is_control() || c.is_whitespace() || matches!(c, '\\' | '"'))
    {
        return None;
    }
    let (scheme, rest) = url.split_once("://")?;
    let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let (host, path) = rest.split_at(end);
    let clean = !host.is_empty()
        && host
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-'));
    clean.then(|| (scheme.to_ascii_lowercase(), host.to_ascii_lowercase(), path))
}

pub fn is_music(url: &str) -> bool {
    split(url).is_some_and(|(s, h, _)| s == "https" && h == "music.youtube.com")
}

fn is_sign_in(host: &str, path: &str) -> bool {
    match host {
        "accounts.google.com" | "accounts.youtube.com" => true,
        // Tras iniciar sesión, Google pasa por su dominio del país (accounts.google.es...).
        _ => host
            .strip_prefix("accounts.google.")
            .is_some_and(|country| {
                let two = |s: &str| s.len() == 2 && s.bytes().all(|b| b.is_ascii_lowercase());
                let known = match country.split_once('.') {
                    None => two(country),
                    Some((second, tld)) => matches!(second, "co" | "com") && two(tld),
                };
                known && path.starts_with("/accounts/")
            }),
    }
}

/// Las páginas de www.youtube.com por las que pasa entrar o salir de la cuenta. El resto de
/// YouTube no es YouTube Music y va al navegador.
fn is_youtube_sign_in(host: &str, path: &str) -> bool {
    let first = path
        .trim_start_matches('/')
        .split(['/', '?', '#'])
        .next()
        .unwrap_or("");
    matches!(host, "www.youtube.com" | "youtube.com" | "m.youtube.com")
        && matches!(first, "signin" | "signin_passive" | "logout")
}

pub fn is_sign_in_page(url: &str) -> bool {
    split(url).is_some_and(|(s, host, path)| s == "https" && is_sign_in(&host, path))
}

/// Los pasos por los que Google devuelve a YouTube Music con la sesión ya iniciada.
pub fn is_way_back(url: &str) -> bool {
    split(url).is_some_and(|(s, host, path)| {
        let path = path.split(['?', '#']).next().unwrap_or("");
        s == "https"
            && match host.as_str() {
                "accounts.google.com" => path.ends_with("/CheckCookie"),
                "accounts.youtube.com" => path.starts_with("/accounts/"),
                _ => is_sign_in(&host, path) || is_youtube_sign_in(&host, path),
            }
    })
}

/// YouTube, pero no YouTube Music. Al volver de iniciar sesión, su portada es un desvío.
pub fn is_youtube(url: &str) -> bool {
    split(url).is_some_and(|(s, host, _)| {
        s == "https"
            && matches!(
                host.as_str(),
                "www.youtube.com" | "youtube.com" | "m.youtube.com"
            )
    })
}

/// Navegación de la propia página oficial.
pub fn page(url: &str) -> Destination {
    let Some((scheme, host, path)) = split(url) else {
        return Destination::Blocked;
    };
    let inside = matches!(
        host.as_str(),
        "music.youtube.com"
            | "consent.youtube.com"
            | "consent.google.com"
            | "myaccount.google.com"
            | "gds.google.com"
    ) || is_sign_in(&host, path)
        || is_youtube_sign_in(&host, path);
    match (scheme.as_str(), inside) {
        ("https", true) => Destination::Inside,
        ("http" | "https", _) => Destination::Browser,
        _ => Destination::Blocked,
    }
}

/// Ventanas emergentes: dentro solo las de inicio de sesión.
pub fn popup(url: &str) -> Destination {
    match split(url) {
        Some((s, host, path)) if s == "https" && is_sign_in(&host, path) => Destination::Inside,
        Some((s, ..)) if s == "https" || s == "http" => Destination::Browser,
        _ => Destination::Blocked,
    }
}

/// Dirección apta para el registro: sin ruta, consulta ni fragmento.
pub fn for_log(url: &str) -> String {
    split(url).map_or_else(
        || "(dirección no válida)".into(),
        |(s, h, _)| format!("{s}://{h}"),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use Destination::*;

    #[test]
    fn official_pages_stay_inside() {
        for url in [
            "https://music.youtube.com/",
            "https://music.youtube.com/watch?v=a",
            "https://accounts.google.com/ServiceLogin?x=1",
            "https://consent.youtube.com/m?continue=a",
            "https://accounts.google.com.mx/accounts/SetSID",
            "https://accounts.google.es/accounts/SetSID",
            "https://www.youtube.com/signin?next=a",
            "https://www.youtube.com/logout",
        ] {
            assert_eq!(page(url), Inside, "{url}");
        }
    }

    #[test]
    fn other_sites_go_to_the_browser() {
        for url in [
            "https://example.com",
            "http://music.youtube.com/",
            "https://music.youtube.com.evil.com/",
            "https://evil.com/music.youtube.com",
            "https://accounts.google.evil/accounts/SetSID",
            "https://accounts.google.es/otra",
            "https://notyoutube.com",
            "https://www.youtube.com/",
            "https://www.youtube.com/watch?v=a",
            "https://www.youtube.com/signinx",
            "https://m.youtube.com/?a=/signin",
        ] {
            assert_eq!(page(url), Browser, "{url}");
        }
    }

    #[test]
    fn odd_addresses_are_blocked() {
        for url in [
            "javascript:alert(1)",
            "file:///C:/a",
            "https://music.youtube.com@evil.com/",
            "https://music.youtube.com:8443/",
            "about:blank",
            "",
            "ms-settings://a",
            "https://a.com/\" /x",
            "https://a.com\\b",
        ] {
            assert_eq!(page(url), Blocked, "{url}");
            assert_eq!(popup(url), Blocked, "{url}");
        }
    }

    #[test]
    fn only_sign_in_popups_stay() {
        assert_eq!(popup("https://accounts.google.com/o/oauth2"), Inside);
        assert_eq!(popup("https://music.youtube.com/watch?v=a"), Browser);
    }

    #[test]
    fn the_way_back_from_google_is_known() {
        for url in [
            "https://accounts.google.com/CheckCookie?continue=a",
            "https://accounts.youtube.com/accounts/SetSID?ssdc=1",
            "https://accounts.google.com.mx/accounts/SetSID",
            "https://www.youtube.com/signin?next=a",
        ] {
            assert!(is_way_back(url), "{url}");
        }
        for url in [
            "https://accounts.google.com/v3/signin/challenge/dp?a=/CheckCookie",
            "https://accounts.google.com/ServiceLogin",
            "https://music.youtube.com/",
            "https://gds.google.com/web/chip",
        ] {
            assert!(!is_way_back(url), "{url}");
        }
        assert!(
            is_youtube("https://www.youtube.com/?a=b") && !is_youtube("https://music.youtube.com/")
        );
    }

    #[test]
    fn origin_and_log() {
        assert!(is_music("https://music.youtube.com/search?q=a"));
        assert!(!is_music("http://music.youtube.com/"));
        assert!(!is_music("https://music.youtube.com.evil.com/"));
        assert_eq!(
            for_log("https://music.youtube.com/search?q=secreto"),
            "https://music.youtube.com"
        );
    }
}

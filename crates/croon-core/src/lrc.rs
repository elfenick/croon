//! Lector de letras en formato LRC.

/// Líneas ordenadas por tiempo, en segundos. Vacío si no hay ninguna marca de tiempo.
pub fn parse(source: &str) -> Vec<(f64, String)> {
    let mut offset = 0.0;
    let mut lines = Vec::new();
    for raw in source.trim_start_matches('\u{feff}').lines() {
        let mut rest = raw.trim();
        let mut stamps = Vec::new();
        while let Some((tag, after)) = rest.strip_prefix('[').and_then(|r| r.split_once(']')) {
            if let Some(time) = timestamp(tag) {
                stamps.push(time);
            } else if stamps.is_empty() && tag.contains(':') {
                if let Some(ms) = tag.strip_prefix("offset:") {
                    offset = ms
                        .trim()
                        .parse::<f64>()
                        .ok()
                        .filter(|n| n.is_finite())
                        .unwrap_or(0.0)
                        / 1000.0;
                }
            } else {
                break; // Texto entre corchetes, por ejemplo [Coro].
            }
            rest = after.trim_start();
        }
        let text = without_word_times(rest);
        lines.extend(stamps.into_iter().map(|t| (t, text.clone())));
    }
    for line in &mut lines {
        line.0 = (line.0 - offset).max(0.0);
    }
    lines.sort_by(|a, b| a.0.total_cmp(&b.0));
    lines
}

/// mm:ss, mm:ss.xx, mm:ss.xxx o mm:ss:xx.
fn timestamp(tag: &str) -> Option<f64> {
    let (minutes, seconds) = tag.trim().split_once(':')?;
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    let (whole, fraction) = seconds.split_once(['.', ':']).unwrap_or((seconds, "0"));
    if !digits(minutes) || !digits(whole) || !digits(fraction) || minutes.len() > 4 {
        return None;
    }
    let seconds: f64 = format!("{whole}.{fraction}").parse().ok()?;
    (seconds < 60.0).then_some(minutes.parse::<f64>().ok()? * 60.0 + seconds)
}

/// Quita las marcas por palabra <mm:ss.xx> del LRC ampliado.
fn without_word_times(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some((before, after)) = rest.split_once('<') {
        out.push_str(before);
        match after.split_once('>') {
            Some((tag, tail)) if timestamp(tag).is_some() => rest = tail,
            _ => {
                out.push('<');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_times_and_ignores_metadata() {
        let l = parse("\u{feff}[ar:Alguien]\r\n[ti:Algo]\r\n[00:12.50]Hola\r\n[01:02.345] mundo \r\n[02:03]fin");
        assert_eq!(
            l,
            vec![
                (12.5, "Hola".into()),
                (62.345, "mundo".into()),
                (123.0, "fin".into())
            ]
        );
    }

    #[test]
    fn repeated_stamps_are_sorted() {
        let l = parse("[00:30.00][00:10.00]Coro\n[00:20.00]Verso");
        assert_eq!(
            l.iter().map(|l| l.0).collect::<Vec<_>>(),
            [10.0, 20.0, 30.0]
        );
        assert_eq!(l[0].1, "Coro");
    }

    #[test]
    fn keeps_blank_lines_as_pauses_and_bracketed_text() {
        let l = parse("[00:01.00]\n[00:02.00][Coro] a < b");
        assert_eq!(l, vec![(1.0, String::new()), (2.0, "[Coro] a < b".into())]);
    }

    #[test]
    fn applies_offset_and_removes_word_times() {
        let l = parse("[offset:500]\n[00:00.20]a\n[00:02.00]<00:02.00> uno <00:02.50> dos");
        assert_eq!(l, vec![(0.0, "a".into()), (1.5, "uno dos".into())]);
    }

    #[test]
    fn garbage_gives_nothing() {
        for bad in [
            "",
            "hola\nmundo",
            "[xx:yy]a",
            "[00:99.00]a",
            "[",
            "[]",
            "[-1:00]x",
            "[1:2",
        ] {
            assert!(parse(bad).is_empty(), "{bad}");
        }
    }
}

//! Los temas de color. De aquí salen los colores de la interfaz, los de la página oficial y los de
//! la barra de título: ningún otro sitio los decide.

use serde::Serialize;

pub const DEFAULT: &str = "croon";

/// Cada nombre es también el de su variable CSS. Los valores son #rrggbb.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Colors {
    /// El fondo de las pantallas y de la página.
    pub fondo: &'static str,
    /// Las barras de arriba y de abajo, y la barra de título.
    pub hondo: &'static str,
    /// Botones, filas bajo el mouse y separadores.
    pub relieve: &'static str,
    pub texto: &'static str,
    /// Texto secundario y bordes de controles.
    pub suave: &'static str,
    /// Lo que se escribe sobre `texto` y sobre los colores de versión.
    pub tinta: &'static str,
    /// El botón principal bajo el mouse.
    pub realce: &'static str,
    /// La barra de desplazamiento.
    pub barra: &'static str,
    // Los que significan algo: qué versión suena. `vivo` es también el de los errores.
    pub estudio: &'static str,
    pub video: &'static str,
    pub vivo: &'static str,
    pub cover: &'static str,
    pub remix: &'static str,
    /// Un anuncio, o el reproductor sin datos.
    pub neutro: &'static str,
}

impl Colors {
    pub fn entries(&self) -> [(&'static str, &'static str); 14] {
        [
            ("fondo", self.fondo),
            ("hondo", self.hondo),
            ("relieve", self.relieve),
            ("texto", self.texto),
            ("suave", self.suave),
            ("tinta", self.tinta),
            ("realce", self.realce),
            ("barra", self.barra),
            ("estudio", self.estudio),
            ("video", self.video),
            ("vivo", self.vivo),
            ("cover", self.cover),
            ("remix", self.remix),
            ("neutro", self.neutro),
        ]
    }
}

/// Se manda tal cual a la interfaz, que con esto dibuja las muestras y cambia de tema al momento.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Theme {
    pub id: &'static str,
    pub name: &'static str,
    pub light: bool,
    /// Los controles llevan borde: entre sus fondos no hay diferencia que los separe.
    pub outlined: bool,
    pub colors: Colors,
}

pub const THEMES: &[Theme] = &[
    // El de siempre: verde de sala y rosa.
    Theme {
        id: "croon",
        name: "Croon",
        light: false,
        outlined: false,
        colors: Colors {
            fondo: "#12503f",
            hondo: "#082d23",
            relieve: "#1d6852",
            texto: "#fdeef1",
            suave: "#c1dacf",
            tinta: "#082d23",
            realce: "#ffffff",
            barra: "#5aa38b",
            estudio: "#f6a5ba",
            video: "#7fd6e8",
            vivo: "#ffa04d",
            cover: "#cfe06f",
            remix: "#c4b2fb",
            neutro: "#d8dfd9",
        },
    },
    // Azul de pantalón con hilo ocre.
    Theme {
        id: "mezclilla",
        name: "Mezclilla",
        light: false,
        outlined: false,
        colors: Colors {
            fondo: "#24456b",
            hondo: "#142a45",
            relieve: "#34597f",
            texto: "#f3f0e6",
            suave: "#c3d2e2",
            tinta: "#142a45",
            realce: "#ffffff",
            barra: "#7f9fc2",
            estudio: "#f5b95f",
            video: "#8fe0dc",
            vivo: "#ffa294",
            cover: "#c5e08a",
            remix: "#d9b8f5",
            neutro: "#dfe3e6",
        },
    },
    // Tinto oscuro con celeste.
    Theme {
        id: "vino",
        name: "Vino",
        light: false,
        outlined: false,
        colors: Colors {
            fondo: "#521a2e",
            hondo: "#330d1b",
            relieve: "#6f2a42",
            texto: "#fbeee9",
            suave: "#e0bcc4",
            tinta: "#330d1b",
            realce: "#ffffff",
            barra: "#b06a80",
            estudio: "#a9d3ee",
            video: "#8fe3c0",
            vivo: "#ffa95c",
            cover: "#ece07c",
            remix: "#dcb4f7",
            neutro: "#e9dcd6",
        },
    },
    // Gris de banqueta con amarillo de pintura vial.
    Theme {
        id: "cemento",
        name: "Cemento",
        light: false,
        outlined: false,
        colors: Colors {
            fondo: "#404345",
            hondo: "#292b2d",
            relieve: "#535759",
            texto: "#f5f4f0",
            suave: "#d2d4d2",
            tinta: "#232526",
            realce: "#ffffff",
            barra: "#969b9d",
            estudio: "#f2dc5a",
            video: "#94d4f2",
            vivo: "#ffad7a",
            cover: "#a4dcae",
            remix: "#e0baf0",
            neutro: "#e2e2de",
        },
    },
    // Casi negro y de poca luz, para la noche.
    Theme {
        id: "vela",
        name: "Vela",
        light: false,
        outlined: false,
        colors: Colors {
            fondo: "#13100d",
            hondo: "#0a0806",
            relieve: "#2b241d",
            texto: "#d8cabb",
            suave: "#a39485",
            tinta: "#0a0806",
            realce: "#ece0d2",
            barra: "#75685b",
            estudio: "#ad8d66",
            video: "#5a9ca7",
            vivo: "#d27a5c",
            cover: "#969c5a",
            remix: "#a08fbb",
            neutro: "#9b9896",
        },
    },
    // Claro y frío, con tinta azul.
    Theme {
        id: "nube",
        name: "Nube",
        light: true,
        outlined: false,
        colors: Colors {
            fondo: "#eef2f6",
            hondo: "#d6dfe9",
            relieve: "#c6d2df",
            texto: "#14263b",
            suave: "#3b4f66",
            tinta: "#f7fafc",
            realce: "#0a1626",
            barra: "#6f8398",
            estudio: "#1c4b9c",
            video: "#005b66",
            vivo: "#9a2f0c",
            cover: "#445408",
            remix: "#73309a",
            neutro: "#5a5148",
        },
    },
    // Claro y ácido, con frambuesa.
    Theme {
        id: "limonada",
        name: "Limonada",
        light: true,
        outlined: false,
        colors: Colors {
            fondo: "#f3f3c4",
            hondo: "#dfe48f",
            relieve: "#cdd676",
            texto: "#1b3320",
            suave: "#3d5226",
            tinta: "#fbfbe6",
            realce: "#0c1d11",
            barra: "#7a8a2e",
            estudio: "#9c1550",
            video: "#06505f",
            vivo: "#8a3500",
            cover: "#2f5710",
            remix: "#5b2f96",
            neutro: "#4f463f",
        },
    },
    // Contraste alto: negro, blanco y bordes marcados.
    Theme {
        id: "nitido",
        name: "Nítido",
        light: false,
        outlined: true,
        colors: Colors {
            fondo: "#000000",
            hondo: "#000000",
            relieve: "#12307a",
            texto: "#ffffff",
            suave: "#e4e8f2",
            tinta: "#000000",
            realce: "#ffffff",
            barra: "#e4e8f2",
            estudio: "#ffe45c",
            video: "#7de8ff",
            vivo: "#ffb890",
            cover: "#a6f58a",
            remix: "#e6c4ff",
            neutro: "#e8e8e8",
        },
    },
];

/// El tema con ese id o, si no existe, el de siempre.
pub fn find(id: &str) -> &'static Theme {
    THEMES
        .iter()
        .find(|theme| theme.id == id)
        .unwrap_or(&THEMES[0])
}

impl Theme {
    /// Las variables de la interfaz.
    pub fn ui_css(&self) -> String {
        let scheme = if self.light { "light" } else { "dark" };
        let border = if self.outlined {
            self.colors.suave
        } else {
            "transparent"
        };
        let mut css = format!(":root{{color-scheme:{scheme};--borde:{border};");
        for (name, value) in self.colors.entries() {
            css += &format!("--{name}:{value};");
        }
        css + "}"
    }

    /// Las variables de la página oficial. Va detrás de colores.css, que trae las del tema de siempre.
    pub fn page_css(&self) -> String {
        let c = &self.colors;
        let mut css = String::from("html{");
        for (name, value) in c.entries() {
            css += &format!("--c-{name}:{value};");
        }
        // El blanco de los botones de la página desentona fuera del tema de siempre, y de noche deslumbra.
        if self.id != DEFAULT {
            css += &format!("--c-blanco:{};--c-negro:{};", c.texto, c.tinta);
        }
        // La página da por hecho un fondo oscuro: aquí sus velos se aclaran y sus textos se oscurecen.
        if self.light {
            css += &format!("--c-segundo:{};--c-seguir:{};", c.suave, c.vivo);
            css += &format!("--c-enlace:{};--c-velo:{};", c.estudio, c.fondo);
            css += "--c-velo-tarjeta:82%;--c-velo-foto:82%;--c-velo-leer:88%;--c-velo-arriba:88%;";
        }
        css + "}"
    }
}

/// Rojo, verde y azul de un color #rrggbb.
pub fn rgb(color: &str) -> (u8, u8, u8) {
    let value = color
        .strip_prefix('#')
        .filter(|digits| digits.len() == 6)
        .and_then(|digits| u32::from_str_radix(digits, 16).ok())
        .unwrap_or(0);
    ((value >> 16) as u8, (value >> 8) as u8, value as u8)
}

/// El mismo color como lo pide Windows: 0x00BBGGRR.
pub fn colorref(color: &str) -> u32 {
    let (r, g, b) = rgb(color);
    u32::from(b) << 16 | u32::from(g) << 8 | u32::from(r)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    /// Las líneas de la letra que no suenan se ven al 75 % sobre la franja (app.css, #versos button).
    const VERSE: f64 = 0.75;

    fn channels(color: &str) -> [f64; 3] {
        let (r, g, b) = rgb(color);
        [r, g, b].map(f64::from)
    }

    fn linear(channels: [f64; 3]) -> [f64; 3] {
        channels.map(|c| {
            let c = c / 255.0;
            if c <= 0.04045 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        })
    }

    /// Contraste según WCAG 2.
    fn contrast(a: [f64; 3], b: [f64; 3]) -> f64 {
        let light = |c| {
            let [r, g, b] = linear(c);
            0.2126 * r + 0.7152 * g + 0.0722 * b + 0.05
        };
        let (a, b) = (light(a), light(b));
        a.max(b) / a.min(b)
    }

    /// Distancia entre dos colores como los percibe el ojo (OKLab).
    fn distance(a: &str, b: &str) -> f64 {
        let lab = |color| {
            let [r, g, b] = linear(channels(color));
            let l = (0.412_221 * r + 0.536_333 * g + 0.051_446 * b).cbrt();
            let m = (0.211_903 * r + 0.680_7 * g + 0.107_397 * b).cbrt();
            let s = (0.088_302 * r + 0.281_719 * g + 0.629_979 * b).cbrt();
            [
                0.210_454 * l + 0.793_618 * m - 0.004_072 * s,
                1.977_998 * l - 2.428_592 * m + 0.450_594 * s,
                0.025_904 * l + 0.782_772 * m - 0.808_676 * s,
            ]
        };
        let (a, b) = (lab(a), lab(b));
        (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f64>().sqrt()
    }

    fn versions(c: &Colors) -> [(&'static str, &'static str); 6] {
        [
            ("estudio", c.estudio),
            ("video", c.video),
            ("vivo", c.vivo),
            ("cover", c.cover),
            ("remix", c.remix),
            ("neutro", c.neutro),
        ]
    }

    #[test]
    fn ids_and_names_are_unique() {
        let unique = |field: fn(&Theme) -> &'static str| {
            THEMES.iter().map(field).collect::<HashSet<_>>().len() == THEMES.len()
        };
        assert!(unique(|t| t.id) && unique(|t| t.name));
        assert_eq!(THEMES[0].id, DEFAULT);
        for theme in THEMES {
            assert!(theme.id.bytes().all(|b| b.is_ascii_lowercase()));
        }
        assert!(THEMES.iter().any(|t| t.light) && THEMES.iter().any(|t| t.outlined));
    }

    #[test]
    fn an_unknown_id_is_the_usual_theme() {
        for theme in THEMES {
            assert_eq!(find(theme.id), theme);
        }
        for id in ["", "CROON", "no-existe"] {
            assert_eq!(find(id).id, DEFAULT);
        }
    }

    #[test]
    fn colors_are_full_hexadecimals() {
        for theme in THEMES {
            for (name, value) in theme.colors.entries() {
                let digits = value.strip_prefix('#').unwrap_or("");
                assert!(
                    digits.len() == 6 && digits.bytes().all(|b| b.is_ascii_hexdigit()),
                    "{} {name}: {value}",
                    theme.id
                );
            }
        }
        assert_eq!(rgb("#082d23"), (8, 45, 35));
        assert_eq!(colorref("#082d23"), 0x0023_2d08);
    }

    #[test]
    fn everything_can_be_read() {
        for theme in THEMES {
            let c = &theme.colors;
            let text = if theme.outlined { 7.0 } else { 4.5 };
            let check = |what: String, a: [f64; 3], b: [f64; 3], least: f64| {
                let ratio = contrast(a, b);
                assert!(ratio >= least, "{} {what}: {ratio:.2} < {least}", theme.id);
            };
            let pair = |what: String, a: &str, b: &str, least: f64| {
                check(what, channels(a), channels(b), least);
            };
            for (name, back) in [
                ("fondo", c.fondo),
                ("hondo", c.hondo),
                ("relieve", c.relieve),
            ] {
                pair(format!("texto en {name}"), c.texto, back, text);
                pair(format!("suave en {name}"), c.suave, back, text);
            }
            pair("tinta en texto".into(), c.tinta, c.texto, text);
            pair("tinta en realce".into(), c.tinta, c.realce, text);
            pair("barra en fondo".into(), c.barra, c.fondo, 3.0);
            for (name, color) in versions(c) {
                // La letra que suena, la cola, los errores y las etiquetas son texto de estos colores.
                pair(format!("{name} en fondo"), color, c.fondo, text);
                pair(format!("{name} en hondo"), color, c.hondo, text);
                pair(format!("tinta en {name}"), c.tinta, color, text);
                // Iconos encendidos y barras de progreso.
                pair(format!("{name} en relieve"), color, c.relieve, 3.0);
                let (ink, back) = (channels(c.tinta), channels(color));
                let verse = std::array::from_fn(|i| ink[i] * VERSE + back[i] * (1.0 - VERSE));
                check(format!("verso en {name}"), verse, back, text);
            }
        }
    }

    #[test]
    fn colors_with_a_meaning_are_told_apart() {
        for theme in THEMES {
            let all = versions(&theme.colors);
            for (i, (a, x)) in all.iter().enumerate() {
                for (b, y) in &all[i + 1..] {
                    let far = distance(x, y);
                    assert!(far >= 0.055, "{} {a} y {b}: {far:.3}", theme.id);
                }
            }
        }
    }

    #[test]
    fn css_carries_every_color() {
        for theme in THEMES {
            let (ui, page) = (theme.ui_css(), theme.page_css());
            for (name, value) in theme.colors.entries() {
                assert!(ui.contains(&format!("--{name}:{value};")));
                assert!(page.contains(&format!("--c-{name}:{value};")));
            }
            assert_eq!(theme.light, ui.contains("color-scheme:light"));
            assert_eq!(theme.light, page.contains("--c-segundo"));
        }
    }
}

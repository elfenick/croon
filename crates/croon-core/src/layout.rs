//! Zona de la página oficial y posición de la ventana.

use crate::{messages::LayoutRequest, plan::Plan};

pub const MIN_W: f64 = 400.0;
pub const MIN_H: f64 = 300.0;

/// Modo mini, en píxeles lógicos: solo los mandos, con la franja de la letra si está encendida.
const MINI_W: f64 = 420.0;
const MINI_H: f64 = 134.0;
const STRIP_H: f64 = 46.0;
/// Con menos, YouTube encoge su reproductor hasta no dejar ver el anuncio.
const MINI_PAGE_W: f64 = 640.0;
const MINI_PAGE_H: f64 = 500.0;

/// Lo que ocupa la cola desplegada.
const QUEUE_H: f64 = 320.0;
/// Tamaño de la ventana al salir del modo mini, sin contar el marco.
const STANDARD: (f64, f64) = (1280.0, 800.0);

/// Tamaño del modo mini. Con la página a la vista crece para dejarle más de su mínimo, y la cola
/// no se despliega: la enseña la propia página.
pub fn mini_size(page: bool, lyrics: bool, queue: bool) -> (f64, f64) {
    let strip = if page || lyrics { STRIP_H } else { 0.0 };
    if page {
        (MINI_PAGE_W, MINI_H + strip + MINI_PAGE_H)
    } else {
        (MINI_W, MINI_H + strip + if queue { QUEUE_H } else { 0.0 })
    }
}

/// Despliega la ventana mini hasta la altura `h` sin mover los mandos: hacia abajo si cabe, o si
/// no hay más sitio arriba. Devuelve la zona, aún sin ajustar a la pantalla, y si va hacia arriba.
pub fn unfold(mini: Area, h: i32, work: Area) -> (Area, bool) {
    let below = work.y + work.h - (mini.y + mini.h);
    let above = mini.y - work.y;
    let up = h - mini.h > below && above > below;
    let y = if up { mini.y + mini.h - h } else { mini.y };
    (Area { y, h, ..mini }, up)
}

/// La ventana normal al salir del modo mini: tamaño estándar, centrada y siempre entera en la
/// pantalla. `frame` es lo que añade el marco, en píxeles físicos.
pub fn standard(work: Area, scale: f64, frame: (i32, i32)) -> Area {
    // En pantallas pequeñas deja un margen, para que no parezca maximizada.
    let fit = |len: f64, frame: i32, total: i32| {
        ((len * scale).round() as i32 + frame).min((f64::from(total) * 0.92).round() as i32)
    };
    let (w, h) = (
        fit(STANDARD.0, frame.0, work.w),
        fit(STANDARD.1, frame.1, work.h),
    );
    Area {
        x: work.x + (work.w - w) / 2,
        y: work.y + (work.h - h) / 2,
        w,
        h,
    }
}

/// Un punto del camino de una zona a otra. `t` va de 0 a 1: sale deprisa y llega despacio.
pub fn between(from: Area, to: Area, t: f64) -> Area {
    let t = 1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(4);
    // Se mueven los bordes, no el tamaño: así un borde que no cambia se queda quieto.
    let edge = |a: i32, b: i32| (f64::from(a) + f64::from(b - a) * t).round() as i32;
    let (x, y) = (edge(from.x, to.x), edge(from.y, to.y));
    Area {
        x,
        y,
        w: edge(from.x + from.w, to.x + to.w) - x,
        h: edge(from.y + from.h, to.y + to.h) - y,
    }
}

/// Mete una ventana entera en la zona de trabajo; si no cabe, manda la esquina superior izquierda.
pub fn inside(window: Area, work: Area) -> (i32, i32) {
    let fit = |at: i32, len: i32, start: i32, total: i32| at.min(start + total - len).max(start);
    (
        fit(window.x, window.w, work.x, work.w),
        fit(window.y, window.h, work.y, work.h),
    )
}

/// Zona final en píxeles físicos.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Placement {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub visible: bool,
}

/// Aplica las reglas: solo Premium puede ocultar la página, mínimo 400 x 300 y siempre
/// dentro de la ventana. `last_visible` es la última zona visible pedida, que se usa cuando
/// se rechaza una petición de ocultar.
pub fn place(
    request: LayoutRequest,
    last_visible: Option<LayoutRequest>,
    plan: Plan,
    scale: f64,
    window: (u32, u32),
) -> Placement {
    let hidden = !request.visible && plan == Plan::Premium;
    let zone = if request.visible || hidden {
        request
    } else {
        last_visible.unwrap_or(request)
    };
    let scale = if scale.is_finite() && scale > 0.0 {
        scale
    } else {
        1.0
    };
    let (x, w) = axis(
        zone.x * scale,
        zone.w * scale,
        MIN_W * scale,
        f64::from(window.0),
    );
    let (y, h) = axis(
        zone.y * scale,
        zone.h * scale,
        MIN_H * scale,
        f64::from(window.1),
    );
    Placement {
        x,
        y,
        w,
        h,
        visible: !hidden,
    }
}

fn axis(start: f64, len: f64, min: f64, total: f64) -> (i32, i32) {
    let start = if start.is_finite() { start } else { 0.0 };
    let len = if len.is_finite() { len } else { 0.0 };
    let min = min.min(total);
    // Se redondean los bordes, no el tamaño, para no dejar una línea de un píxel.
    let left = start.clamp(0.0, total - min).round();
    let right = (start + len).round().clamp((left + min).min(total), total);
    (left as i32, (right - left).ceil() as i32)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Area {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

/// Corrige la ventana guardada. None significa que quedó fuera de todos los monitores.
pub fn fit_window(saved: Area, monitors: &[Area]) -> Option<Area> {
    const GRAB: i32 = 120;
    let monitor = monitors.iter().find(|m| {
        let overlap = (saved.x.saturating_add(saved.w)).min(m.x + m.w) - saved.x.max(m.x);
        overlap >= GRAB && saved.y >= m.y - 8 && saved.y < m.y + m.h - 40
    })?;
    Some(Area {
        w: saved.w.min(monitor.w),
        h: saved.h.min(monitor.h),
        ..saved
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r(x: f64, y: f64, w: f64, h: f64, visible: bool) -> LayoutRequest {
        LayoutRequest {
            x,
            y,
            w,
            h,
            visible,
        }
    }

    #[test]
    fn the_mini_window_leaves_room_for_the_page() {
        assert_eq!(mini_size(false, false, false), (420.0, 134.0));
        assert_eq!(mini_size(false, true, false), (420.0, 180.0));
        assert_eq!(mini_size(false, false, true), (420.0, 454.0));
        let (w, h) = mini_size(true, false, false);
        assert_eq!((w, h - MINI_H - STRIP_H), (640.0, 500.0));
        assert_eq!(mini_size(true, false, true), (w, h));
    }

    #[test]
    fn the_queue_unfolds_where_it_fits_without_moving_the_controls() {
        let area = |x, y, w, h| Area { x, y, w, h };
        let work = area(0, 0, 1920, 1040);
        let (down, up) = unfold(area(100, 100, 420, 134), 454, work);
        assert_eq!((down, up), (area(100, 100, 420, 454), false));
        let (above, up) = unfold(area(1484, 890, 420, 134), 454, work);
        assert_eq!((above, up), (area(1484, 570, 420, 454), true));
        assert_eq!(above.y + above.h, 890 + 134);
        // Otra pantalla, a la izquierda y más arriba.
        let left = area(-1920, -200, 1920, 1040);
        assert!(!unfold(area(-900, -200, 420, 134), 454, left).1);
        assert!(unfold(area(-900, 700, 420, 134), 454, left).1);
    }

    #[test]
    fn leaving_mini_mode_always_fits_on_the_screen() {
        let work = |x, y, w, h| Area { x, y, w, h };
        assert_eq!(
            standard(work(0, 0, 1920, 1040), 1.0, (16, 39)),
            Area {
                x: 312,
                y: 100,
                w: 1296,
                h: 839
            }
        );
        for (screen, scale) in [
            (work(0, 0, 1366, 728), 1.0),
            (work(-2560, 40, 2560, 1400), 1.5),
            (work(1920, -300, 1920, 1032), 1.75),
            (work(0, 0, 800, 560), 2.0),
        ] {
            let a = standard(screen, scale, (16, 39));
            assert_eq!(inside(a, screen), (a.x, a.y), "{screen:?}");
            assert!(a.w < screen.w && a.h < screen.h, "{screen:?}");
        }
    }

    #[test]
    fn the_way_between_two_sizes_starts_and_ends_exactly() {
        let from = Area {
            x: 10,
            y: 900,
            w: 420,
            h: 134,
        };
        let to = Area {
            y: 580,
            h: 454,
            ..from
        };
        assert_eq!(between(from, to, 0.0), from);
        assert_eq!(between(from, to, 1.0), to);
        assert_eq!(between(from, to, 7.0), to);
        for i in 0..=20 {
            let a = between(from, to, f64::from(i) / 20.0);
            assert_eq!((a.x, a.w, a.y + a.h), (10, 420, 1034));
        }
    }

    #[test]
    fn the_mini_window_stays_on_the_screen() {
        let area = |x, y, w, h| Area { x, y, w, h };
        let work = area(0, 0, 1920, 1040);
        assert_eq!(inside(area(1484, 870, 420, 540), work), (1484, 500));
        assert_eq!(inside(area(-50, 20, 420, 165), work), (0, 20));
        assert_eq!(inside(area(9999, -9, 420, 165), work), (1500, 0));
        assert_eq!(inside(area(5, 5, 4000, 3000), work), (0, 0));
    }

    #[test]
    fn only_premium_can_hide_the_page() {
        let hide = r(280.0, 0.0, 800.0, 500.0, false);
        for plan in [Plan::Free, Plan::Unknown, Plan::SignedOut] {
            assert!(place(hide, None, plan, 1.0, (1280, 800)).visible);
        }
        assert!(!place(hide, None, Plan::Premium, 1.0, (1280, 800)).visible);
    }

    #[test]
    fn refused_hide_uses_the_last_visible_zone() {
        let last = r(280.0, 0.0, 800.0, 500.0, true);
        let p = place(
            r(0.0, 0.0, 0.0, 0.0, false),
            Some(last),
            Plan::Free,
            1.0,
            (1280, 800),
        );
        assert_eq!(
            p,
            Placement {
                x: 280,
                y: 0,
                w: 800,
                h: 500,
                visible: true
            }
        );
    }

    #[test]
    fn minimum_size_and_clamping() {
        let p = place(
            r(1200.0, 700.0, 10.0, 10.0, true),
            None,
            Plan::Free,
            1.0,
            (1280, 800),
        );
        assert_eq!(
            p,
            Placement {
                x: 880,
                y: 500,
                w: 400,
                h: 300,
                visible: true
            }
        );
        let p = place(
            r(-50.0, -50.0, 9999.0, 9999.0, true),
            None,
            Plan::Premium,
            1.0,
            (1280, 800),
        );
        assert_eq!(
            p,
            Placement {
                x: 0,
                y: 0,
                w: 1280,
                h: 800,
                visible: true
            }
        );
    }

    #[test]
    fn css_pixels_follow_the_scale() {
        let p = place(
            r(280.0, 10.0, 600.0, 400.0, true),
            None,
            Plan::Free,
            1.5,
            (1920, 1200),
        );
        assert_eq!(
            p,
            Placement {
                x: 420,
                y: 15,
                w: 900,
                h: 600,
                visible: true
            }
        );
        let p = place(
            r(0.0, 0.0, 1.0, 1.0, true),
            None,
            Plan::Free,
            1.5,
            (1920, 1200),
        );
        assert_eq!((p.w, p.h), (600, 450));
    }

    #[test]
    fn strange_numbers_do_not_panic() {
        let p = place(
            r(f64::NAN, 0.0, f64::INFINITY, -5.0, true),
            None,
            Plan::Free,
            0.0,
            (300, 200),
        );
        assert_eq!(
            p,
            Placement {
                x: 0,
                y: 0,
                w: 300,
                h: 200,
                visible: true
            }
        );
        place(
            r(1e300, 1e300, 1e300, 1e300, true),
            None,
            Plan::Free,
            1.25,
            (0, 0),
        );
    }

    #[test]
    fn off_screen_windows_are_corrected() {
        let screen = [Area {
            x: 0,
            y: 0,
            w: 1920,
            h: 1040,
        }];
        let ok = Area {
            x: 100,
            y: 100,
            w: 1200,
            h: 800,
        };
        assert_eq!(fit_window(ok, &screen), Some(ok));
        assert_eq!(fit_window(Area { x: 3000, ..ok }, &screen), None);
        assert_eq!(fit_window(Area { y: -900, ..ok }, &screen), None);
        assert_eq!(
            fit_window(
                Area {
                    x: -32000,
                    y: -32000,
                    ..ok
                },
                &screen
            ),
            None
        );
        assert_eq!(fit_window(Area { w: 4000, ..ok }, &screen).unwrap().w, 1920);
    }
}

//! Dibuja el icono de Croon: un micrófono de los años cuarenta sobre verde botella.
//! Uso: cargo run -p croon-icono

use std::{fs::File, io::BufReader, path::Path};

const BACKGROUND: [f64; 3] = [8.0, 45.0, 35.0]; // #082d23
const CHROME: [f64; 3] = [216.0, 223.0, 217.0]; // #d8dfd9
const STAND: [f64; 3] = [246.0, 165.0, 186.0]; // #f6a5ba
const SAMPLES: u32 = 24;

/// Dentro de un rectángulo de esquinas redondeadas.
fn rounded(x: f64, y: f64, [left, top, width, height, radius]: [f64; 5]) -> bool {
    let over = |v: f64, start: f64, size: f64| {
        (start + radius - v)
            .max(v - (start + size - radius))
            .max(0.0)
    };
    over(x, left, width).hypot(over(y, top, height)) <= radius
}

/// El icono de diseno/iconos/croon.png, en coordenadas de 0 a 100.
fn picture(image: &ico::IconImage, x: f64, y: f64) -> [f64; 3] {
    let at = |v: f64, size: u32| ((v / 100.0 * f64::from(size)) as u32).min(size - 1);
    let (px, py) = (at(x, image.width()), at(y, image.height()));
    let start = ((py * image.width() + px) * 4) as usize;
    let pixel = &image.rgba_data()[start..start + 3];
    [pixel[0], pixel[1], pixel[2]].map(f64::from)
}

/// El mismo dibujo con lo justo para los tamaños de la barra de tareas y las ventanas, donde
/// los detalles del grande se emborronan.
fn simple(x: f64, y: f64) -> [f64; 3] {
    if rounded(x, y, [27.0, 7.0, 46.0, 61.0, 23.0]) {
        let dark = [27.0, 44.0]
            .iter()
            .any(|top| (*top..top + 8.0).contains(&y));
        return if dark { BACKGROUND } else { CHROME };
    }
    let away = ((x - 50.0).abs() - 23.0) / 13.0;
    let voice = (y - 40.0).abs() < 3.5 + 13.0 * (-away * away).exp();
    let post = (x - 50.0).abs() < 6.0 && (60.0..86.0).contains(&y);
    let foot = (x - x.clamp(34.0, 66.0)).hypot(y - 86.0) < 6.0;
    if voice || post || foot {
        STAND
    } else {
        BACKGROUND
    }
}

fn render(size: u32, image: &ico::IconImage) -> Vec<u8> {
    let mut out = Vec::with_capacity((size * size * 4) as usize);
    for py in 0..size {
        for px in 0..size {
            let (mut sum, mut hits) = ([0.0; 3], 0.0);
            for i in 0..SAMPLES * SAMPLES {
                let at = |p: u32, s: u32| {
                    (f64::from(p) + (f64::from(s) + 0.5) / f64::from(SAMPLES)) * 100.0
                        / f64::from(size)
                };
                let (x, y) = (at(px, i % SAMPLES), at(py, i / SAMPLES));
                if rounded(x, y, [0.0, 0.0, 100.0, 100.0, 21.0]) {
                    let c = if size <= 32 {
                        simple(x, y)
                    } else {
                        picture(image, x, y)
                    };
                    hits += 1.0;
                    for (total, channel) in sum.iter_mut().zip(c) {
                        *total += channel;
                    }
                }
            }
            for total in sum {
                out.push(if hits > 0.0 {
                    (total / hits).round() as u8
                } else {
                    0
                });
            }
            out.push((hits * 255.0 / f64::from(SAMPLES * SAMPLES)).round() as u8);
        }
    }
    out
}

fn main() -> std::io::Result<()> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let source = File::open(root.join("../../diseno/iconos/croon.png"))?;
    let image = ico::IconImage::read_png(BufReader::new(source))?;
    let mut icon = ico::IconDir::new(ico::ResourceType::Icon);
    for size in [16, 20, 24, 32, 40, 48, 64, 128, 256] {
        let drawn = ico::IconImage::from_rgba_data(size, size, render(size, &image));
        // PNG solo en el grande: algunas herramientas no leen PNG en los tamaños pequeños.
        icon.add_entry(if size == 256 {
            ico::IconDirEntry::encode_as_png(&drawn)?
        } else {
            ico::IconDirEntry::encode_as_bmp(&drawn)?
        });
    }
    let path = root.join("../croon-app/croon.ico");
    icon.write(File::create(&path)?)?;
    println!("Icono escrito en {}", path.display());
    Ok(())
}

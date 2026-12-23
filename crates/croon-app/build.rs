//! Incluye web/ en el ejecutable. Mientras no exista, usa una página provisional.

use std::{env, fs, path::Path, path::PathBuf};

const PLACEHOLDER: &str = "<!doctype html><html lang=\"es\"><meta charset=\"utf-8\"><title>Croon</title>\
<body style=\"background:#082d23;color:#f6a5ba;font-family:sans-serif\">Interfaz pendiente</body></html>";

fn walk(dir: &Path, base: &Path, found: &mut Vec<(String, PathBuf)>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            walk(&path, base, found);
        } else if let Ok(name) = path.strip_prefix(base) {
            found.push((
                format!("/{}", name.to_string_lossy().replace('\\', "/")),
                path.clone(),
            ));
        }
    }
}

/// Para pasar la tipografía a la página oficial dentro de un guion.
fn base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let group = chunk
            .iter()
            .fold(0u32, |all, byte| all << 8 | u32::from(*byte))
            << (8 * (3 - chunk.len()));
        for i in 0..4 {
            out.push(if i <= chunk.len() {
                ALPHABET[(group >> (18 - 6 * i) & 63) as usize] as char
            } else {
                '='
            });
        }
    }
    out
}

fn main() {
    let root = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let out = PathBuf::from(env::var("OUT_DIR").unwrap());
    let web = root.join("../../web");
    let (ui, bridge) = (web.join("ui"), web.join("bridge/bridge.js"));
    for path in [&web, &ui, &bridge, &root.join("croon.ico")] {
        println!("cargo:rerun-if-changed={}", path.display());
    }
    println!("cargo:rerun-if-changed=build.rs");

    let mut files = Vec::new();
    walk(&ui, &ui, &mut files);
    if !files.iter().any(|(name, _)| name == "/index.html") {
        println!("cargo:warning=Falta web/ui/index.html: se usa una página provisional");
        let path = out.join("index.html");
        fs::write(&path, PLACEHOLDER).unwrap();
        files.push(("/index.html".into(), path));
    }
    files.sort();
    let mut code = String::from("pub static FILES: &[(&str, &[u8])] = &[\n");
    for (name, path) in &files {
        println!("cargo:rerun-if-changed={}", path.display());
        let path = path.canonicalize().unwrap();
        code += &format!(
            "    ({name:?}, include_bytes!({:?})),\n",
            path.display().to_string()
        );
    }
    code += "];\n";
    let script = fs::read_to_string(&bridge).unwrap_or_else(|_| {
        println!("cargo:warning=Falta web/bridge/bridge.js: se compila sin puente");
        String::new()
    });
    code += &format!("pub static BRIDGE: &str = {script:?};\n");
    let dress = fs::read_to_string(web.join("bridge/vestido.css")).unwrap_or_default();
    code += &format!("pub static DRESS: &str = {dress:?};\n");
    let colors = fs::read_to_string(web.join("bridge/colores.css")).unwrap_or_default();
    code += &format!("pub static COLORS: &str = {colors:?};\n");
    let font = fs::read(ui.join("fonts/MonaSans.woff2")).unwrap_or_default();
    code += &format!("pub static FONT_BASE64: &str = {:?};\n", base64(&font));
    fs::write(out.join("web.rs"), code).unwrap();

    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        winresource::WindowsResource::new()
            .set_icon(&root.join("croon.ico").to_string_lossy())
            .set("ProductName", "Croon")
            .set("FileDescription", "Croon")
            .set(
                "LegalCopyright",
                "Proyecto no oficial, sin relación con Google ni YouTube",
            )
            .set_language(0x0c0a)
            .set_manifest_file(&root.join("croon.manifest").to_string_lossy())
            .compile()
            .expect("no se pudo compilar el recurso de Windows");
    }
}

//! Genera `assets/logo.png` (512 px, fondo transparente) y `assets/fiserr.ico`
//! (16 a 256 px) a partir de `assets/logo.tex`.
//!
//! Uso: `cargo run --example generar_logo`

use std::path::Path;
use std::process::Command;

use image::codecs::ico::{IcoEncoder, IcoFrame};
use image::imageops::FilterType;
use image::{ExtendedColorType, ImageEncoder};

fn main() -> anyhow::Result<()> {
    let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
    let build = std::env::temp_dir().join("fiserr-logo");
    std::fs::create_dir_all(&build)?;
    let ok = Command::new("pdflatex")
        .args(["-interaction=nonstopmode", "-halt-on-error"])
        .arg(format!("-output-directory={}", build.display()))
        .arg(assets.join("logo.tex"))
        .status()?
        .success();
    anyhow::ensure!(ok, "pdflatex falló");
    let pdf = build.join("logo.pdf");

    // pdftocairo conserva la transparencia de las esquinas redondeadas.
    let prefix = build.join("logo_png");
    let ok = Command::new("pdftocairo")
        .args(["-png", "-transp", "-singlefile", "-scale-to", "1024"])
        .arg(&pdf)
        .arg(&prefix)
        .status()?
        .success();
    anyhow::ensure!(ok, "pdftocairo falló");
    let big = image::open(prefix.with_extension("png"))?.to_rgba8();

    let png = image::imageops::resize(&big, 512, 512, FilterType::Lanczos3);
    png.save(assets.join("logo.png"))?;

    let mut frames = Vec::new();
    for size in [16u32, 24, 32, 48, 64, 128, 256] {
        let img = image::imageops::resize(&big, size, size, FilterType::Lanczos3);
        let mut bytes = Vec::new();
        image::codecs::png::PngEncoder::new(&mut bytes).write_image(img.as_raw(), size, size, ExtendedColorType::Rgba8)?;
        frames.push(IcoFrame::with_encoded(bytes, size, size, ExtendedColorType::Rgba8)?);
    }
    let file = std::fs::File::create(assets.join("fiserr.ico"))?;
    IcoEncoder::new(file).encode_images(&frames)?;
    println!("Escritos assets/logo.png y assets/fiserr.ico");
    Ok(())
}

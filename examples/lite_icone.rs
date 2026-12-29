//! Writes the app icon's PNG and Windows .ico from `packaging/icons/*.svg`:
//! `cargo run --example lite_icone`, in the project's folder.

use std::io::Write as _;

fn png(size: u32) -> Vec<u8> {
    let rgba = zapfast::util::app_icon_rgba(size as usize);
    let mut bytes = std::io::Cursor::new(Vec::new());
    image::write_buffer_with_format(
        &mut bytes,
        &rgba,
        size,
        size,
        image::ColorType::Rgba8,
        image::ImageFormat::Png,
    )
    .expect("the icon encodes");
    bytes.into_inner()
}

fn main() -> std::io::Result<()> {
    std::fs::write("packaging/macos/icon-1024.png", png(1024))?;
    let sizes = [16_u32, 20, 24, 32, 40, 48, 64, 128, 256];
    let images: Vec<Vec<u8>> = sizes.iter().map(|size| png(*size)).collect();
    let mut ico = std::fs::File::create("packaging/windows/zapfast.ico")?;
    ico.write_all(&[0, 0, 1, 0, sizes.len() as u8, 0])?;
    let mut offset = 6 + 16 * sizes.len() as u32;
    for (size, image) in sizes.iter().zip(&images) {
        // 256 is written as zero.
        ico.write_all(&[*size as u8, *size as u8, 0, 0, 1, 0, 32, 0])?;
        ico.write_all(&(image.len() as u32).to_le_bytes())?;
        ico.write_all(&offset.to_le_bytes())?;
        offset += image.len() as u32;
    }
    for image in &images {
        ico.write_all(image)?;
    }
    Ok(())
}

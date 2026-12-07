// Smoke test for the toolbox: one precompiled crate and the tb library.
use anyhow::Result;

fn main() -> Result<()> {
    println!("{}", serde_json::json!({"ok": true}));
    let png = tb::img::encode(&image::DynamicImage::new_rgb8(2, 2), image::ImageFormat::Png)?;
    println!("png bytes: {}", png.len());
    Ok(())
}

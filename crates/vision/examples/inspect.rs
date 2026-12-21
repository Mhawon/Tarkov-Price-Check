//! Affiche les barres de titre trouvées dans des captures PNG.
//! `cargo run --release -p tpc-vision --example inspect -- captures/*.png`

use tpc_vision::{Frame, PixelFormat, find_title_bars};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    for path in std::env::args().skip(1) {
        let image = image::open(&path)?.to_rgba8();
        let (w, h) = (image.width() as usize, image.height() as usize);
        let frame = Frame::new(&image, w, h, w * 4, PixelFormat::Rgba).ok_or("image vide")?;
        println!("{path}");
        for b in find_title_bars(&frame) {
            println!(
                "  x={} y={} {}x{}, titre {}x{}",
                b.x, b.y, b.width, b.height, b.title.width, b.title.height
            );
        }
    }
    Ok(())
}

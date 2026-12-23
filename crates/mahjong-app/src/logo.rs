use std::sync::OnceLock;

use rune::Pixels;

pub fn pixels() -> &'static Pixels {
    static LOGO: OnceLock<Pixels> = OnceLock::new();
    LOGO.get_or_init(|| {
        let image = rune::image::png_rgba8(include_bytes!("../../../chinese_majhong.png"))
            .expect("embedded game logo must be a valid PNG");
        let (width, height) = image.dimensions();
        Pixels::from_rgba(width, height, image.into_raw())
    })
}

use crate::color::Color;

#[derive(Debug, Clone)]
pub enum Texture {
    // Raw 8-bit RGBA pixels row-major
    ImageRgba8 {
        width: u32,
        height: u32,
        data: Vec<u8>,
    },
}

impl Texture {
    pub fn sample_rgba(&self, u: f32, v: f32) -> (u8, u8, u8, u8) {
        match self {
            Texture::ImageRgba8 {
                width,
                height,
                data,
            } => {
                let x = (u.clamp(0.0, 1.0) * (*width as f32 - 1.0)).round() as u32;
                let y = ((1.0 - v.clamp(0.0, 1.0)) * (*height as f32 - 1.0)).round() as u32; // flip V
                let idx = ((y * *width + x) * 4) as usize;
                (data[idx], data[idx + 1], data[idx + 2], data[idx + 3])
            }
        }
    }

    pub fn sample_color(&self, u: f32, v: f32) -> Color {
        let (r, g, b, _a) = self.sample_rgba(u, v);
        Color::new(r as f64 / 255.0, g as f64 / 255.0, b as f64 / 255.0)
    }
}

pub trait TextureLoader {
    fn load_image(&self, path: &str) -> Result<Texture, String>;
}

pub struct ImageCrateLoader;

impl TextureLoader for ImageCrateLoader {
    fn load_image(&self, path: &str) -> Result<Texture, String> {
        let img = image::open(path).map_err(|e| e.to_string())?.to_rgba8();
        let (w, h) = img.dimensions();
        Ok(Texture::ImageRgba8 {
            width: w,
            height: h,
            data: img.into_raw(),
        })
    }
}

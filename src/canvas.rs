use crate::color::Color;

#[derive(Debug)]
pub struct Canvas {
    pixels: Vec<u32>,
    width: usize,
    height: usize,
}

impl Clone for Canvas {
    fn clone(&self) -> Self {
        Canvas {
            pixels: self.pixels.clone(),
            width: self.width,
            height: self.height,
        }
    }
}

impl Canvas {
    pub fn new(width: usize, height: usize) -> Self {
        Canvas {
            pixels: vec![0; width * height],
            width,
            height,
        }
    }

    pub fn to_ppm(&self) -> String {
        let mut ppm = String::new();
        ppm.push_str(&format!("P3\n{} {}\n255\n", self.width, self.height));
        for y in 0..self.height {
            let mut row = String::new();
            for x in 0..self.width {
                let uint_color = self.get_pixel(x, y).unwrap();
                let color = Color::from_u32(uint_color);
                let r = (color.red() * 255.0).round() as u8;
                let g = (color.green() * 255.0).round() as u8;
                let b = (color.blue() * 255.0).round() as u8;
                row.push_str(&format!("{} {} {}\n", r, g, b));
            }
            ppm.push_str(&row);
            ppm.push('\n');
        }
        ppm
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    pub fn write_pixel(&mut self, x: usize, y: usize, color: u32) {
        if x < self.width && y < self.height {
            self.pixels[y * self.width + x] = color;
        }
    }

    pub fn fill(&mut self, color: u32) {
        self.pixels.fill(color);
    }

    pub fn get_pixel(&self, x: usize, y: usize) -> Option<u32> {
        if x < self.width && y < self.height {
            Some(self.pixels[y * self.width + x])
        } else {
            None
        }
    }

    pub fn get_pixel_mut(&mut self, x: usize, y: usize) -> Option<&mut u32> {
        if x < self.width && y < self.height {
            Some(&mut self.pixels[y * self.width + x])
        } else {
            None
        }
    }

    pub fn get_pixels(&self) -> &[u32] {
        &self.pixels
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_canvas_creation() {
        let canvas = Canvas::new(10, 20);
        assert_eq!(canvas.width(), 10);
        assert_eq!(canvas.height(), 20);
    }

    #[test]
    fn test_canvas_write_pixel() {
        let mut canvas = Canvas::new(10, 20);
        let red = Color::new(1.0, 0.0, 0.0);
        canvas.write_pixel(2, 3, red.to_u32());
        assert_eq!(canvas.get_pixel(2, 3), Some(red.to_u32()));
    }
}

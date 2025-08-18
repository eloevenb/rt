use crate::constants::EPSILON;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::fmt::Debug;
use std::ops::Add;
use std::ops::Mul;
use std::ops::Sub;

#[derive(Debug, Clone, Copy)]
pub struct Color {
    pub rgb: [f64; 3],
}

impl Color {
    pub const BLACK: Color = Self {
        rgb: [0.0, 0.0, 0.0],
    };
    pub const WHITE: Color = Self {
        rgb: [1.0, 1.0, 1.0],
    };
    pub const RED: Color = Self {
        rgb: [1.0, 0.0, 0.0],
    };
    pub const GREEN: Color = Self {
        rgb: [0.0, 1.0, 0.0],
    };
    pub const BLUE: Color = Self {
        rgb: [0.0, 0.0, 1.0],
    };
    pub const DARK_GRAY: Color = Self {
        rgb: [0.2, 0.2, 0.2],
    };
    pub const LIGHT_GRAY: Color = Self {
        rgb: [0.8, 0.8, 0.8],
    };

    pub fn new(red: f64, green: f64, blue: f64) -> Self {
        Color {
            rgb: [red, green, blue],
        }
    }

    pub fn to_u32(&self) -> u32 {
        let r = (self.red() * 255.0).clamp(0.0, 255.0) as u32;
        let g = (self.green() * 255.0).clamp(0.0, 255.0) as u32;
        let b = (self.blue() * 255.0).clamp(0.0, 255.0) as u32;
        (r << 16) | (g << 8) | b
    }

    pub fn from_u32(color: u32) -> Self {
        let r = ((color >> 16) & 0xFF) as f64 / 255.0;
        let g = ((color >> 8) & 0xFF) as f64 / 255.0;
        let b = (color & 0xFF) as f64 / 255.0;
        Color::new(r, g, b)
    }

    pub fn red(&self) -> f64 {
        self.rgb[0]
    }

    pub fn green(&self) -> f64 {
        self.rgb[1]
    }

    pub fn blue(&self) -> f64 {
        self.rgb[2]
    }

    fn approx_eq(a: f64, b: f64) -> bool {
        (a - b).abs() < EPSILON
    }
}

impl Add<Color> for Color {
    type Output = Color;

    fn add(self, other: Color) -> Color {
        Color::new(
            self.red() + other.red(),
            self.green() + other.green(),
            self.blue() + other.blue(),
        )
    }
}

impl Sub<Color> for Color {
    type Output = Color;

    fn sub(self, other: Color) -> Color {
        Color::new(
            self.red() - other.red(),
            self.green() - other.green(),
            self.blue() - other.blue(),
        )
    }
}

impl Mul<Color> for Color {
    type Output = Color;

    fn mul(self, other: Color) -> Color {
        Color::new(
            self.red() * other.red(),
            self.green() * other.green(),
            self.blue() * other.blue(),
        )
    }
}

impl Mul<f64> for Color {
    type Output = Color;

    fn mul(self, scalar: f64) -> Color {
        Color::new(
            self.red() * scalar,
            self.green() * scalar,
            self.blue() * scalar,
        )
    }
}

impl Mul<Color> for f64 {
    type Output = Color;
    fn mul(self, c: Color) -> Color {
        c * self
    }
}

impl PartialEq for Color {
    fn eq(&self, other: &Self) -> bool {
        Color::approx_eq(self.red(), other.red())
            && Color::approx_eq(self.green(), other.green())
            && Color::approx_eq(self.blue(), other.blue())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add_color() {
        let a = Color::new(0.9, 0.6, 0.75);
        let b = Color::new(0.7, 0.1, 0.25);
        let c = a + b;
        assert!((c.red() - 1.6).abs() < EPSILON);
        assert!((c.green() - 0.7).abs() < EPSILON);
        assert!((c.blue() - 1.0).abs() < EPSILON);
    }

    #[test]
    fn test_sub_color() {
        let a = Color::new(0.9, 0.6, 0.75);
        let b = Color::new(0.7, 0.1, 0.25);
        let c = a - b;
        assert!((c.red() - 0.2).abs() < EPSILON);
        assert!((c.green() - 0.5).abs() < EPSILON);
        assert!((c.blue() - 0.5).abs() < EPSILON);
    }

    #[test]
    fn test_mul_color_scalar() {
        let a = Color::new(0.2, 0.3, 0.4);
        let c = a * 2.0;
        assert!((c.red() - 0.4).abs() < EPSILON);
        assert!((c.green() - 0.6).abs() < EPSILON);
        assert!((c.blue() - 0.8).abs() < EPSILON);
    }

    #[test]
    fn test_mul_color() {
        let a = Color::new(1.0, 0.2, 0.4);
        let b = Color::new(0.9, 1.0, 0.1);
        let c = a * b;
        assert!((c.red() - 0.9).abs() < EPSILON);
        assert!((c.green() - 0.2).abs() < EPSILON);
        assert!((c.blue() - 0.04).abs() < EPSILON);
    }

    #[test]
    fn test_to_u32() {
        let c = Color::new(1.0, 0.2, 0.4);
        let u = c.to_u32();
        assert_eq!(u, 0xFF3366);
    }

    #[test]
    fn test_from_u32() {
        let u = 0xFF3366;
        let c = Color::from_u32(u);
        assert!((c.red() - 1.0).abs() < EPSILON);
        assert!((c.green() - 0.2).abs() < EPSILON);
        assert!((c.blue() - 0.4).abs() < EPSILON);
    }
}

use std::ops::Add;
use std::ops::Sub;
use std::ops::Mul;
use std::cmp::PartialEq;
use std::clone::Clone;
use std::fmt::Debug;

#[derive(Debug, Clone, Copy)]
pub struct Color {
	rgb: [f64; 3]
}

impl Color {
	pub fn new(red: f64, green: f64, blue: f64) -> Self {
		Color { rgb: [red, green, blue] }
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
		const EPSILON: f64 = 1e-6;
		(a - b).abs() < EPSILON
	}
}

impl Add<Color> for Color {
	type Output = Color;

	fn add(self, other: Color) -> Color {
		Color::new(
			self.red() + other.red(),
			self.green() + other.green(),
			self.blue() + other.blue()
		)
	}
}

impl Sub<Color> for Color {
	type Output = Color;

	fn sub(self, other: Color) -> Color {
		Color::new(
			self.red() - other.red(),
			self.green() - other.green(),
			self.blue() - other.blue()
		)
	}
}

impl Mul<Color> for Color {
	type Output = Color;

	fn mul(self, other: Color) -> Color {
		Color::new(
			self.red() * other.red(),
			self.green() * other.green(),
			self.blue() * other.blue()
		)
	}
}

impl Mul<f64> for Color {
	type Output = Color;

	fn mul(self, scalar: f64) -> Color {
		Color::new(
			self.red() * scalar,
			self.green() * scalar,
			self.blue() * scalar
		)
	}
}

impl PartialEq for Color {
	fn eq(&self, other: &Self) -> bool {
		Color::approx_eq(self.red(), other.red()) &&
		Color::approx_eq(self.green(), other.green()) &&
		Color::approx_eq(self.blue(), other.blue())
	}
}
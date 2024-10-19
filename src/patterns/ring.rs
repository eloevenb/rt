use super::Pattern;
use crate::color::Color;
use crate::matrix::Matrix;
use crate::tuple::Tuple;

#[derive(Debug)]
pub struct RingPattern {
	a: Color,
	b: Color,
	transform: Matrix
}

impl RingPattern {
	pub fn new(a: Color, b: Color) -> RingPattern {
		Self { a, b, transform: Matrix::identity(4, 4) }
	}
}

impl Pattern for RingPattern {
	fn pattern_at(&self, point: &Tuple) -> Color {
		if (point.z().powi(2) + point.x().powi(2)).sqrt().floor() % 2.0 == 0.0 {
			self.a
		} else {
			self.b
		}
	}

	fn get_transform(&self) -> &Matrix {
		&self.transform
	}

	fn set_transform(&mut self, transform: Matrix) {
		self.transform = transform
	}
}

#[cfg(test)]
mod test {
	use super::*;

	#[test]
	fn test_ring_pattern_extends_in_x_and_z() {
		let ring_pattern = RingPattern::new(Color::WHITE, Color::BLACK);
		assert_eq!(ring_pattern.pattern_at(&Tuple::new_point(0.0, 0.0, 0.0)), Color::WHITE);
		assert_eq!(ring_pattern.pattern_at(&Tuple::new_point(1.0, 0.0, 0.0)), Color::BLACK);
		assert_eq!(ring_pattern.pattern_at(&Tuple::new_point(0.0, 0.0, 1.0)), Color::BLACK);
		assert_eq!(ring_pattern.pattern_at(&Tuple::new_point(0.708, 0.0, 0.708)), Color::BLACK);
	}
}
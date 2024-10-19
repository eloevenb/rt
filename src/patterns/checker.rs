use super::Pattern;
use crate::matrix::Matrix;
use crate::tuple::Tuple;
use crate::color::Color;

#[derive(Debug)]
pub struct CheckerPattern {
	a: Color,
	b: Color,
	transform: Matrix
}

impl CheckerPattern {
	pub fn new(a: Color, b: Color) -> Self {
		Self { a, b, transform: Matrix::identity(4, 4)}
	}
}

impl Pattern for CheckerPattern {
	fn get_transform(&self) -> &Matrix {
		&self.transform
	}

	fn set_transform(&mut self, transform: Matrix) {
		self.transform = transform
	}

	fn pattern_at(&self, point: &Tuple) -> Color {
		if (point.x().floor() + point.y().floor() + point.z().floor()) % 2.0 == 0.0 {
			self.a
		} else {
			self.b
		}
	}
}

#[cfg(test)]
mod test {
	use super::*;

	#[test]
	fn test_checker_pattern_repeats_in_x() {
		let checker_pattern = CheckerPattern::new(Color::WHITE, Color::BLACK);
		assert_eq!(checker_pattern.pattern_at(&Tuple::new_point(0.0, 0.0, 0.0)), Color::WHITE);
		assert_eq!(checker_pattern.pattern_at(&Tuple::new_point(0.99, 0.0, 0.0)), Color::WHITE);
		assert_eq!(checker_pattern.pattern_at(&Tuple::new_point(1.01, 0.0, 0.0)), Color::BLACK);
	}

	#[test]
	fn test_checker_pattern_repeats_in_y() {
		let checker_pattern = CheckerPattern::new(Color::WHITE, Color::BLACK);
		assert_eq!(checker_pattern.pattern_at(&Tuple::new_point(0.0, 0.0, 0.0)), Color::WHITE);
		assert_eq!(checker_pattern.pattern_at(&Tuple::new_point(0.0, 0.99, 0.0)), Color::WHITE);
		assert_eq!(checker_pattern.pattern_at(&Tuple::new_point(0.0, 1.01, 0.0)), Color::BLACK);
	}

	#[test]
	fn test_checker_pattern_repeats_in_z() {
		let checker_pattern = CheckerPattern::new(Color::WHITE, Color::BLACK);
		assert_eq!(checker_pattern.pattern_at(&Tuple::new_point(0.0, 0.0, 0.0)), Color::WHITE);
		assert_eq!(checker_pattern.pattern_at(&Tuple::new_point(0.0, 0.0, 0.99)), Color::WHITE);
		assert_eq!(checker_pattern.pattern_at(&Tuple::new_point(0.0, 0.0, 1.01)), Color::BLACK);
	}

}
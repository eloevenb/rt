use crate::tuple::Tuple;
use crate::color::Color;
use crate::matrix::Matrix;
use crate::patterns::Pattern;

#[derive(Debug, Clone)]
pub struct StripePattern {
    a: Color,
    b: Color,
    transform: Matrix,
}

impl StripePattern {
    pub fn new(a: Color, b: Color) -> Self {
        Self {
            a,
            b,
            transform: Matrix::identity(4, 4),
        }
    }
}

impl Pattern for StripePattern {
    fn pattern_at(&self, point: &Tuple) -> Color {
        if point.x().floor() as i32 % 2 == 0 {
            self.a
        } else {
            self.b
        }
    }

    fn set_transform(&mut self, transform: Matrix) {
        self.transform = transform;
    }

    fn get_transform(&self) -> &Matrix {
        &self.transform
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tuple::Tuple;
    use crate::color::Color;

    #[test]
	fn test_stripe_pattern_constant_in_y() {
		let pattern = StripePattern::new(Color::new(1.0, 1.0, 1.0), Color::new(0.0, 0.0, 0.0));
		assert_eq!(pattern.pattern_at(&Tuple::new_point(0.0, 0.0, 0.0)), Color::new(1.0, 1.0, 1.0));
		assert_eq!(pattern.pattern_at(&Tuple::new_point(0.0, 1.0, 0.0)), Color::new(1.0, 1.0, 1.0));
		assert_eq!(pattern.pattern_at(&Tuple::new_point(0.0, 2.0, 0.0)), Color::new(1.0, 1.0, 1.0));
	}

	#[test]
	fn test_stripe_pattern_constant_in_z() {
		let pattern = StripePattern::new(Color::new(1.0, 1.0, 1.0), Color::new(0.0, 0.0, 0.0));
		assert_eq!(pattern.pattern_at(&Tuple::new_point(0.0, 0.0, 0.0)), Color::new(1.0, 1.0, 1.0));
		assert_eq!(pattern.pattern_at(&Tuple::new_point(0.0, 0.0, 1.0)), Color::new(1.0, 1.0, 1.0));
		assert_eq!(pattern.pattern_at(&Tuple::new_point(0.0, 0.0, 2.0)), Color::new(1.0, 1.0, 1.0));
	}
	
	#[test]
	fn test_stripe_pattern_alternates_in_x() {
		let pattern = StripePattern::new(Color::new(1.0, 1.0, 1.0), Color::new(0.0, 0.0, 0.0));
		assert_eq!(pattern.pattern_at(&Tuple::new_point(0.0, 0.0, 0.0)), Color::new(1.0, 1.0, 1.0));
		assert_eq!(pattern.pattern_at(&Tuple::new_point(0.9, 0.0, 0.0)), Color::new(1.0, 1.0, 1.0));
		assert_eq!(pattern.pattern_at(&Tuple::new_point(1.0, 0.0, 0.0)), Color::new(0.0, 0.0, 0.0));
		assert_eq!(pattern.pattern_at(&Tuple::new_point(-0.1, 0.0, 0.0)), Color::new(0.0, 0.0, 0.0));
		assert_eq!(pattern.pattern_at(&Tuple::new_point(-1.0, 0.0, 0.0)), Color::new(0.0, 0.0, 0.0));
		assert_eq!(pattern.pattern_at(&Tuple::new_point(-1.1, 0.0, 0.0)), Color::new(1.0, 1.0, 1.0));
	}
}

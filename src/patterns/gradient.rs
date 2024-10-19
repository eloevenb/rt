use crate::tuple::Tuple;
use crate::color::Color;
use crate::matrix::Matrix;
use crate::patterns::Pattern;

#[derive(Debug, Clone)]
pub struct GradientPattern {
    a: Color,
    b: Color,
    transform: Matrix,
}

impl GradientPattern {
    pub fn new(a: Color, b: Color) -> Self {
        Self {
            a,
            b,
            transform: Matrix::identity(4, 4),
        }
    }
}

impl Pattern for GradientPattern {
    fn pattern_at(&self, point: &Tuple) -> Color {
        let distance = self.b - self.a;
        let fraction = point.x() - point.x().floor();
        self.a + distance * fraction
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

    #[test]
    fn test_gradient_pattern() {
        let pattern = GradientPattern::new(Color::new(1.0, 0.0, 0.0), Color::new(0.0, 1.0, 0.0));
		let point = Tuple::new_point(0.0, 0.0, 0.0);
		let color = pattern.pattern_at(&point);
		assert_eq!(color, Color::new(1.0, 0.0, 0.0));
    }
}


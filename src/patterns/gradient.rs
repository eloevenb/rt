use crate::color::Color;
use crate::matrix::Matrix;
use crate::patterns::Pattern;
use crate::tuple::Tuple;

#[derive(Debug)]
pub struct GradientPattern {
    a: Box<dyn Pattern>,
    b: Box<dyn Pattern>,
    transform: Matrix,
}

impl GradientPattern {
    pub fn new(a: Box<dyn Pattern>, b: Box<dyn Pattern>) -> Self {
        Self {
            a,
            b,
            transform: Matrix::identity(4, 4),
        }
    }

    pub fn new_with_transform(a: Box<dyn Pattern>, b: Box<dyn Pattern>, transform: Matrix) -> Self {
        Self { a, b, transform }
    }
}

impl Clone for GradientPattern {
    fn clone(&self) -> Self {
        Self {
            a: self.a.clone_box(),
            b: self.b.clone_box(),
            transform: self.transform.clone(),
        }
    }
}

impl Pattern for GradientPattern {
    fn clone_box(&self) -> Box<dyn Pattern> {
        Box::new(self.clone())
    }

    fn pattern_at(&self, point: &Tuple) -> Color {
        let distance = self.b.pattern_at(&point) - self.a.pattern_at(&point);
        let fraction = point.x() - point.x().floor();
        self.a.pattern_at(&point) + distance * fraction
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
    use crate::patterns::solid::SolidPattern;

    #[test]
    fn test_gradient_pattern() {
        let pattern = GradientPattern::new(
            Box::new(SolidPattern::new(Color::new(1.0, 0.0, 0.0))),
            Box::new(SolidPattern::new(Color::new(0.0, 1.0, 0.0))),
        );
        let point = Tuple::new_point(0.0, 0.0, 0.0);
        let color = pattern.pattern_at(&point);
        assert_eq!(color, Color::new(1.0, 0.0, 0.0));
    }
}

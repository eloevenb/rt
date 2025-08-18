use crate::color::Color;
use crate::matrix::Matrix;
use crate::patterns::Pattern;
use crate::tuple::Tuple;

#[derive(Debug)]
pub struct StripePattern {
    a: Box<dyn Pattern>,
    b: Box<dyn Pattern>,
    transform: Matrix,
}

impl StripePattern {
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

impl Clone for StripePattern {
    fn clone(&self) -> Self {
        Self {
            a: self.a.clone_box(),
            b: self.b.clone_box(),
            transform: self.transform.clone(),
        }
    }
}

impl Pattern for StripePattern {
    fn clone_box(&self) -> Box<dyn Pattern> {
        Box::new(self.clone())
    }

    fn pattern_at(&self, point: &Tuple) -> Color {
        if point.x().floor() as i32 % 2 == 0 {
            self.a.pattern_at(&point)
        } else {
            self.b.pattern_at(&point)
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
    use crate::color::Color;
    use crate::patterns::solid::SolidPattern;
    use crate::tuple::Tuple;

    #[test]
    fn test_stripe_pattern_constant_in_y() {
        let pattern = StripePattern::new(
            Box::new(SolidPattern::new(Color::new(1.0, 1.0, 1.0))),
            Box::new(SolidPattern::new(Color::new(0.0, 0.0, 0.0))),
        );
        assert_eq!(
            pattern.pattern_at(&Tuple::new_point(0.0, 0.0, 0.0)),
            Color::new(1.0, 1.0, 1.0)
        );
        assert_eq!(
            pattern.pattern_at(&Tuple::new_point(0.0, 1.0, 0.0)),
            Color::new(1.0, 1.0, 1.0)
        );
        assert_eq!(
            pattern.pattern_at(&Tuple::new_point(0.0, 2.0, 0.0)),
            Color::new(1.0, 1.0, 1.0)
        );
    }

    #[test]
    fn test_stripe_pattern_constant_in_z() {
        let pattern = StripePattern::new(
            Box::new(SolidPattern::new(Color::new(1.0, 1.0, 1.0))),
            Box::new(SolidPattern::new(Color::new(0.0, 0.0, 0.0))),
        );
        assert_eq!(
            pattern.pattern_at(&Tuple::new_point(0.0, 0.0, 0.0)),
            Color::new(1.0, 1.0, 1.0)
        );
        assert_eq!(
            pattern.pattern_at(&Tuple::new_point(0.0, 0.0, 1.0)),
            Color::new(1.0, 1.0, 1.0)
        );
        assert_eq!(
            pattern.pattern_at(&Tuple::new_point(0.0, 0.0, 2.0)),
            Color::new(1.0, 1.0, 1.0)
        );
    }

    #[test]
    fn test_stripe_pattern_alternates_in_x() {
        let pattern = StripePattern::new(
            Box::new(SolidPattern::new(Color::new(1.0, 1.0, 1.0))),
            Box::new(SolidPattern::new(Color::new(0.0, 0.0, 0.0))),
        );
        assert_eq!(
            pattern.pattern_at(&Tuple::new_point(0.0, 0.0, 0.0)),
            Color::new(1.0, 1.0, 1.0)
        );
        assert_eq!(
            pattern.pattern_at(&Tuple::new_point(0.9, 0.0, 0.0)),
            Color::new(1.0, 1.0, 1.0)
        );
        assert_eq!(
            pattern.pattern_at(&Tuple::new_point(1.0, 0.0, 0.0)),
            Color::new(0.0, 0.0, 0.0)
        );
        assert_eq!(
            pattern.pattern_at(&Tuple::new_point(-0.1, 0.0, 0.0)),
            Color::new(0.0, 0.0, 0.0)
        );
        assert_eq!(
            pattern.pattern_at(&Tuple::new_point(-1.0, 0.0, 0.0)),
            Color::new(0.0, 0.0, 0.0)
        );
        assert_eq!(
            pattern.pattern_at(&Tuple::new_point(-1.1, 0.0, 0.0)),
            Color::new(1.0, 1.0, 1.0)
        );
    }
}

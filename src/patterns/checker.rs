use super::Pattern;
use crate::color::Color;
use crate::matrix::Matrix;
use crate::tuple::Tuple;

#[derive(Debug)]
pub struct CheckerPattern {
    a: Box<dyn Pattern>,
    b: Box<dyn Pattern>,
    transform: Matrix,
}

impl CheckerPattern {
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

impl Clone for CheckerPattern {
    fn clone(&self) -> Self {
        Self {
            a: self.a.clone_box(),
            b: self.b.clone_box(),
            transform: self.transform.clone(),
        }
    }
}

impl Pattern for CheckerPattern {
    fn clone_box(&self) -> Box<dyn Pattern> {
        Box::new(self.clone())
    }
    fn get_transform(&self) -> &Matrix {
        &self.transform
    }

    fn set_transform(&mut self, transform: Matrix) {
        self.transform = transform
    }

    fn pattern_at(&self, point: &Tuple) -> Color {
        if (point.x().floor() + point.y().floor() + point.z().floor()) % 2.0 == 0.0 {
            self.a.pattern_at(&point)
        } else {
            self.b.pattern_at(&point)
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::patterns::solid::SolidPattern;

    #[test]
    fn test_checker_pattern_repeats_in_x() {
        let checker_pattern = CheckerPattern::new(
            Box::new(SolidPattern::new(Color::WHITE)),
            Box::new(SolidPattern::new(Color::BLACK)),
        );
        assert_eq!(
            checker_pattern.pattern_at(&Tuple::new_point(0.0, 0.0, 0.0)),
            Color::WHITE
        );
        assert_eq!(
            checker_pattern.pattern_at(&Tuple::new_point(0.99, 0.0, 0.0)),
            Color::WHITE
        );
        assert_eq!(
            checker_pattern.pattern_at(&Tuple::new_point(1.01, 0.0, 0.0)),
            Color::BLACK
        );
    }

    #[test]
    fn test_checker_pattern_repeats_in_y() {
        let checker_pattern = CheckerPattern::new(
            Box::new(SolidPattern::new(Color::WHITE)),
            Box::new(SolidPattern::new(Color::BLACK)),
        );
        assert_eq!(
            checker_pattern.pattern_at(&Tuple::new_point(0.0, 0.0, 0.0)),
            Color::WHITE
        );
        assert_eq!(
            checker_pattern.pattern_at(&Tuple::new_point(0.0, 0.99, 0.0)),
            Color::WHITE
        );
        assert_eq!(
            checker_pattern.pattern_at(&Tuple::new_point(0.0, 1.01, 0.0)),
            Color::BLACK
        );
    }

    #[test]
    fn test_checker_pattern_repeats_in_z() {
        let checker_pattern = CheckerPattern::new(
            Box::new(SolidPattern::new(Color::WHITE)),
            Box::new(SolidPattern::new(Color::BLACK)),
        );
        assert_eq!(
            checker_pattern.pattern_at(&Tuple::new_point(0.0, 0.0, 0.0)),
            Color::WHITE
        );
        assert_eq!(
            checker_pattern.pattern_at(&Tuple::new_point(0.0, 0.0, 0.99)),
            Color::WHITE
        );
        assert_eq!(
            checker_pattern.pattern_at(&Tuple::new_point(0.0, 0.0, 1.01)),
            Color::BLACK
        );
    }
}

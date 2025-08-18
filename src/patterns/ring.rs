use super::Pattern;
use crate::color::Color;
use crate::matrix::Matrix;
use crate::tuple::Tuple;

#[derive(Debug)]
pub struct RingPattern {
    a: Box<dyn Pattern>,
    b: Box<dyn Pattern>,
    transform: Matrix,
}

impl RingPattern {
    pub fn new(a: Box<dyn Pattern>, b: Box<dyn Pattern>) -> RingPattern {
        Self {
            a,
            b,
            transform: Matrix::identity(4, 4),
        }
    }

    pub fn new_with_transform(
        a: Box<dyn Pattern>,
        b: Box<dyn Pattern>,
        transform: Matrix,
    ) -> RingPattern {
        Self { a, b, transform }
    }
}

impl Clone for RingPattern {
    fn clone(&self) -> Self {
        Self {
            a: self.a.clone_box(),
            b: self.b.clone_box(),
            transform: self.transform.clone(),
        }
    }
}

impl Pattern for RingPattern {
    fn clone_box(&self) -> Box<dyn Pattern> {
        Box::new(self.clone())
    }

    fn pattern_at(&self, point: &Tuple) -> Color {
        let distance = (point.x().powi(2) + point.z().powi(2)).sqrt();
        if distance.floor() as i32 % 2 == 0 {
            self.a.pattern_at(&point)
        } else {
            self.b.pattern_at(&point)
        }
    }

    fn get_transform(&self) -> &Matrix {
        &self.transform
    }

    fn set_transform(&mut self, transform: Matrix) {
        self.transform = transform;
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::patterns::solid::SolidPattern;

    #[test]
    fn test_ring_pattern_extends_in_x_and_z() {
        let ring_pattern = RingPattern::new(
            Box::new(SolidPattern::new(Color::WHITE)),
            Box::new(SolidPattern::new(Color::BLACK)),
        );
        assert_eq!(
            ring_pattern.pattern_at(&Tuple::new_point(0.0, 0.0, 0.0)),
            Color::WHITE
        );
        assert_eq!(
            ring_pattern.pattern_at(&Tuple::new_point(1.0, 0.0, 0.0)),
            Color::BLACK
        );
        assert_eq!(
            ring_pattern.pattern_at(&Tuple::new_point(0.0, 0.0, 1.0)),
            Color::BLACK
        );
        assert_eq!(
            ring_pattern.pattern_at(&Tuple::new_point(0.708, 0.0, 0.708)),
            Color::BLACK
        );
    }
}

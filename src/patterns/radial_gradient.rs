use super::Pattern;
use crate::color::Color;
use crate::matrix::Matrix;
use crate::tuple::Tuple;

#[derive(Debug)]
pub struct RadialGradientPattern {
    a: Box<dyn Pattern>,
    b: Box<dyn Pattern>,
    transform: Matrix,
}

impl RadialGradientPattern {
    pub fn new(a: Box<dyn Pattern>, b: Box<dyn Pattern>) -> RadialGradientPattern {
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
    ) -> RadialGradientPattern {
        Self { a, b, transform }
    }
}

impl Clone for RadialGradientPattern {
    fn clone(&self) -> Self {
        Self {
            a: self.a.clone_box(),
            b: self.b.clone_box(),
            transform: self.transform.clone(),
        }
    }
}

impl Pattern for RadialGradientPattern {
    fn clone_box(&self) -> Box<dyn Pattern> {
        Box::new(self.clone())
    }

    fn pattern_at(&self, point: &Tuple) -> Color {
        let fraction = (point.z().powi(2) + point.x().powi(2)).sqrt() / 2.0;
        self.a.pattern_at(&point)
            + (self.b.pattern_at(&point) - self.a.pattern_at(&point)) * fraction
    }

    fn get_transform(&self) -> &Matrix {
        &self.transform
    }

    fn set_transform(&mut self, transform: Matrix) {
        self.transform = transform
    }
}

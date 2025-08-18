use super::Pattern;
use crate::color::Color;
use crate::matrix::Matrix;
use crate::tuple::Tuple;

#[derive(Debug)]
pub struct BlendedPattern {
    a: Box<dyn Pattern>,
    b: Box<dyn Pattern>,
    transform: Matrix,
}

impl BlendedPattern {
    pub fn new(a: Box<dyn Pattern>, b: Box<dyn Pattern>) -> BlendedPattern {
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
    ) -> BlendedPattern {
        Self { a, b, transform }
    }
}

impl Clone for BlendedPattern {
    fn clone(&self) -> Self {
        Self {
            a: self.a.clone_box(),
            b: self.b.clone_box(),
            transform: self.transform.clone(),
        }
    }
}

impl Pattern for BlendedPattern {
    fn clone_box(&self) -> Box<dyn Pattern> {
        Box::new(self.clone())
    }
    fn pattern_at(&self, point: &Tuple) -> Color {
        (self.a.pattern_at(&point) + self.b.pattern_at(&point)) * 0.5
    }

    fn get_transform(&self) -> &Matrix {
        &self.transform
    }

    fn set_transform(&mut self, transform: Matrix) {
        self.transform = transform
    }
}

use super::Pattern;
use crate::color::Color;
use crate::matrix::Matrix;
use crate::tuple::Tuple;

#[derive(Debug)]
pub struct SolidPattern {
    a: Color,
    transform: Matrix,
}

impl SolidPattern {
    pub fn new(a: Color) -> SolidPattern {
        Self {
            a,
            transform: Matrix::identity(4, 4),
        }
    }

    pub fn new_with_transform(a: Color, transform: Matrix) -> SolidPattern {
        Self { a, transform }
    }
}

impl Clone for SolidPattern {
    fn clone(&self) -> Self {
        Self {
            a: self.a.clone(),
            transform: self.transform.clone(),
        }
    }
}

impl Pattern for SolidPattern {
    fn clone_box(&self) -> Box<dyn Pattern> {
        Box::new(self.clone())
    }

    fn pattern_at(&self, _point: &Tuple) -> Color {
        self.a
    }

    fn get_transform(&self) -> &Matrix {
        &self.transform
    }

    fn set_transform(&mut self, transform: Matrix) {
        self.transform = transform
    }
}

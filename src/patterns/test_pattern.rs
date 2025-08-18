use super::Pattern;
use crate::color::Color;
use crate::matrix::Matrix;
use crate::tuple::Tuple;

#[derive(Debug)]
pub struct TestPattern {
    transform: Matrix,
}

impl TestPattern {
    pub fn new() -> Self {
        Self {
            transform: Matrix::identity(4, 4),
        }
    }

    pub fn new_with_transform(transform: Matrix) -> Self {
        Self { transform }
    }
}

impl Clone for TestPattern {
    fn clone(&self) -> Self {
        Self {
            transform: self.transform.clone(),
        }
    }
}

impl Pattern for TestPattern {
    fn clone_box(&self) -> Box<dyn Pattern> {
        Box::new(self.clone())
    }

    fn pattern_at(&self, point: &Tuple) -> Color {
        Color::new(point.x(), point.y(), point.z())
    }

    fn set_transform(&mut self, transform: Matrix) {
        self.transform = transform;
    }

    fn get_transform(&self) -> &Matrix {
        &self.transform
    }
}

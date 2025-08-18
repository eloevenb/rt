use super::Pattern;
use crate::color::Color;
use crate::matrix::Matrix;
use crate::tuple::Tuple;

#[derive(Debug)]
pub struct OutlinePattern {
    pattern: Box<dyn Pattern>,
    color: Color,
    width: f64,
}

impl OutlinePattern {
    pub fn new(pattern: Box<dyn Pattern>, color: Color, width: f64) -> OutlinePattern {
        Self {
            pattern,
            color,
            width,
        }
    }
}

impl Clone for OutlinePattern {
    fn clone(&self) -> Self {
        Self {
            pattern: self.pattern.clone_box(),
            color: self.color.clone(),
            width: self.width,
        }
    }
}

impl Pattern for OutlinePattern {
    fn clone_box(&self) -> Box<dyn Pattern> {
        Box::new(self.clone())
    }

    fn pattern_at(&self, point: &Tuple) -> Color {
        if (point.x() - point.x().floor()) < self.width {
            self.color
        } else {
            self.pattern.pattern_at(point)
        }
    }

    fn set_transform(&mut self, transform: Matrix) {
        self.pattern.set_transform(transform)
    }

    fn get_transform(&self) -> &Matrix {
        self.pattern.get_transform()
    }
}

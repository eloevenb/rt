use crate::tuple::Tuple;
use crate::color::Color;
use crate::matrix::Matrix;
use crate::objects::Object;
pub mod stripe;
pub mod gradient;
use std::fmt::Debug;

pub trait Pattern: Send + Sync + Debug {
	fn color_at(&self, point: &Tuple) -> Color;
    fn color_at_object(&self, object: &dyn Object, point: &Tuple) -> Color {
		let object_point = object.get_transform().inverse() * point.clone();
		let pattern_point = self.get_transform().inverse() * object_point;
		self.color_at(&pattern_point)
	}
    fn set_transform(&mut self, transform: Matrix);
    fn get_transform(&self) -> &Matrix;
}


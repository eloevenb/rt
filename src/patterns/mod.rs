use crate::tuple::Tuple;
use crate::color::Color;
use crate::matrix::Matrix;
use crate::objects::Object;
pub mod stripe;
pub mod gradient;
pub mod ring;
pub mod checker;
pub mod radial_gradient;
pub mod solid;
pub mod blended;
pub mod perlin_noise;
pub mod test_pattern;
pub mod outline;
use std::fmt::Debug;

pub trait Pattern: Debug + Send + Sync {
	fn clone_box(&self) -> Box<dyn Pattern>;
	fn pattern_at(&self, point: &Tuple) -> Color;
    fn pattern_at_object(&self, object: Box<dyn Object>, point: &Tuple) -> Color {
		let local_point = object.world_to_object(point);
		let pattern_point = self.get_transform().inverse() * local_point;
		self.pattern_at(&pattern_point)
	}
    fn set_transform(&mut self, transform: Matrix);
    fn get_transform(&self) -> &Matrix;
}


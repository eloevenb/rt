use crate::color::Color;
use crate::matrix::Matrix;
use crate::objects::Object;
use crate::tuple::Tuple;
pub mod blended;
pub mod checker;
pub mod gradient;
pub mod outline;
pub mod perlin_noise;
pub mod radial_gradient;
pub mod ring;
pub mod solid;
pub mod stripe;
pub mod test_pattern;
use std::fmt::Debug;

pub trait Pattern: Debug + Send + Sync {
    fn clone_box(&self) -> Box<dyn Pattern>;
    fn pattern_at(&self, point: &Tuple) -> Color;
    fn pattern_at_object(&self, object: &dyn Object, point: &Tuple) -> Color {
        let local_point = self.get_transform().inverse() * object.world_to_object(point);
        self.pattern_at(&local_point)
    }
    fn set_transform(&mut self, transform: Matrix);
    fn get_transform(&self) -> &Matrix;
}

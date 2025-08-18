use crate::color::Color;
use crate::tuple::Tuple;

#[derive(Debug, Clone)]
pub struct PointLight {
    pub position: Tuple,
    pub intensity: Color,
}

impl PointLight {
    pub fn new(position: Tuple, intensity: Color) -> PointLight {
        PointLight {
            position,
            intensity,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_light_creation() {
        let light = PointLight::new(Tuple::new_point(1.0, 2.0, 3.0), Color::new(1.0, 1.0, 1.0));
        assert_eq!(light.position, Tuple::new_point(1.0, 2.0, 3.0));
        assert_eq!(light.intensity, Color::new(1.0, 1.0, 1.0));
    }
}

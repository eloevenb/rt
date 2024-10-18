use crate::color::Color;
use crate::light::PointLight;
use crate::object::Object;
use crate::sphere::Sphere;
use crate::tuple::Tuple;

#[derive(Debug)]
pub struct World {
    pub objects: Vec<Box<dyn Object>>,
    pub lights: Vec<PointLight>,
}

impl World {
    pub fn new() -> Self {
        Self {
            objects: Vec::new(),
            lights: Vec::new(),
        }
    }

    pub fn default() -> Self {
        let mut world = Self::new();
		world.objects.push(Box::new(Sphere::new()));
		world.lights.push(PointLight::new(Tuple::new_point(-10.0, 10.0, -10.0), Color::new(1.0, 1.0, 1.0)));
        // Add default objects and lights here
        // Example:
        // world.objects.push(Box::new(Sphere::new()));
        // world.lights.push(PointLight::new(...));
        world
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_world() {
        let world = World::new();
        assert_eq!(world.objects.len(), 0);
        assert_eq!(world.lights.len(), 0);
    }

    #[test]
    fn test_default_world() {
        let world = World::default();
        assert_eq!(world.objects.len(), 1);
        assert_eq!(world.lights.len(), 1);
    }
}

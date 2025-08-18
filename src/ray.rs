use crate::matrix::Matrix;
use crate::tuple::Tuple;

#[derive(Debug, Clone)]
pub struct Ray {
    pub origin: Tuple,
    pub direction: Tuple,
}

impl Ray {
    pub fn new(origin: Tuple, direction: Tuple) -> Self {
        Self { origin, direction }
    }

    pub fn position(&self, t: f64) -> Tuple {
        self.origin.clone() + self.direction.clone() * t
    }

    pub fn transform(&self, transform: Matrix) -> Self {
        Self {
            origin: transform * self.origin.clone(),
            direction: transform * self.direction.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ray() {
        let ray = Ray::new(
            Tuple::new_point(1.0, 2.0, 3.0),
            Tuple::new_vector(4.0, 5.0, 6.0),
        );
        assert_eq!(ray.origin, Tuple::new_point(1.0, 2.0, 3.0));
        assert_eq!(ray.direction, Tuple::new_vector(4.0, 5.0, 6.0));
    }

    #[test]
    fn test_position() {
        let ray = Ray::new(
            Tuple::new_point(2.0, 3.0, 4.0),
            Tuple::new_vector(1.0, 0.0, 0.0),
        );
        assert_eq!(ray.position(0.0), Tuple::new_point(2.0, 3.0, 4.0));
        assert_eq!(ray.position(1.0), Tuple::new_point(3.0, 3.0, 4.0));
        assert_eq!(ray.position(-1.0), Tuple::new_point(1.0, 3.0, 4.0));
        assert_eq!(ray.position(2.5), Tuple::new_point(4.5, 3.0, 4.0));
    }

    #[test]
    fn test_translate_ray() {
        let ray = Ray::new(
            Tuple::new_point(1.0, 2.0, 3.0),
            Tuple::new_vector(0.0, 1.0, 0.0),
        );
        let transform = Matrix::translation(3.0, 4.0, 5.0);
        let ray2 = ray.transform(transform);
        assert_eq!(ray2.origin, Tuple::new_point(4.0, 6.0, 8.0));
        assert_eq!(ray2.direction, Tuple::new_vector(0.0, 1.0, 0.0));
    }

    #[test]
    fn test_scale_ray() {
        let ray = Ray::new(
            Tuple::new_point(1.0, 2.0, 3.0),
            Tuple::new_vector(0.0, 1.0, 0.0),
        );
        let transform = Matrix::scaling(2.0, 3.0, 4.0);
        let ray2 = ray.transform(transform);
        assert_eq!(ray2.origin, Tuple::new_point(2.0, 6.0, 12.0));
        assert_eq!(ray2.direction, Tuple::new_vector(0.0, 3.0, 0.0));
    }
}

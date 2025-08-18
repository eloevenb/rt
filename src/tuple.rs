use crate::approx_eq;
use crate::constants::{POINT_W, VECTOR_W};
use std::cmp::PartialEq;
use std::ops::Add;
use std::ops::Div;
use std::ops::Mul;
use std::ops::Neg;
use std::ops::Sub;

#[derive(Debug, PartialEq, Clone)]
pub struct Tuple {
    pub coordinates: [f64; 4],
}

impl Tuple {
    pub fn new(x: f64, y: f64, z: f64, w: f64) -> Self {
        Tuple {
            coordinates: [x, y, z, w],
        }
    }

    pub fn new_point(x: f64, y: f64, z: f64) -> Self {
        Tuple::new(x, y, z, POINT_W)
    }

    pub fn new_vector(x: f64, y: f64, z: f64) -> Self {
        Tuple::new(x, y, z, VECTOR_W)
    }

    pub fn is_point(&self) -> bool {
        approx_eq(self.w(), POINT_W)
    }

    pub fn is_vector(&self) -> bool {
        approx_eq(self.w(), VECTOR_W)
    }

    pub fn magnitude(&self) -> f64 {
        (self.dot(self)).sqrt()
    }

    pub fn normalize(&self) -> Self {
        let coeff = 1.0 / self.magnitude();
        Tuple::new(
            self.x() * coeff,
            self.y() * coeff,
            self.z() * coeff,
            VECTOR_W,
        )
    }

    pub fn dot(&self, other: &Tuple) -> f64 {
        self.x() * other.x() + self.y() * other.y() + self.z() * other.z()
    }

    pub fn cross(&self, other: &Tuple) -> Tuple {
        assert!(self.is_vector() && other.is_vector());
        Tuple::new_vector(
            self.y() * other.z() - self.z() * other.y(),
            self.z() * other.x() - self.x() * other.z(),
            self.x() * other.y() - self.y() * other.x(),
        )
    }

    pub fn rotate(&self, angle: f64) -> Tuple {
        assert!(self.is_vector());
        Tuple::new_vector(
            self.x() * angle.cos() - self.y() * angle.sin(),
            self.x() * angle.sin() + self.y() * angle.cos(),
            self.z(),
        )
    }

    pub fn reflect(&self, normal: &Tuple) -> Tuple {
        assert!(self.is_vector() && normal.is_vector());
        self.clone() - normal.clone() * 2.0 * self.dot(normal)
    }

    pub fn approx_eq(&self, other: &Tuple) -> bool {
        approx_eq(self.x(), other.x())
            && approx_eq(self.y(), other.y())
            && approx_eq(self.z(), other.z())
            && approx_eq(self.w(), other.w())
    }

    pub fn x(&self) -> f64 {
        self.coordinates[0]
    }

    pub fn y(&self) -> f64 {
        self.coordinates[1]
    }

    pub fn z(&self) -> f64 {
        self.coordinates[2]
    }

    pub fn w(&self) -> f64 {
        self.coordinates[3]
    }
}

impl Sub<Tuple> for Tuple {
    type Output = Tuple;

    fn sub(self, other: Tuple) -> Self::Output {
        Self {
            coordinates: [
                self.x() - other.x(),
                self.y() - other.y(),
                self.z() - other.z(),
                self.w() - other.w(),
            ],
        }
    }
}

impl Neg for Tuple {
    type Output = Tuple;

    fn neg(self) -> Self::Output {
        Self {
            coordinates: [-self.x(), -self.y(), -self.z(), self.w()],
        }
    }
}

impl Add<Tuple> for Tuple {
    type Output = Tuple;

    fn add(self, other: Tuple) -> Self::Output {
        Self {
            coordinates: [
                self.x() + other.x(),
                self.y() + other.y(),
                self.z() + other.z(),
                self.w() + other.w(),
            ],
        }
    }
}

impl Mul<f64> for Tuple {
    type Output = Tuple;

    fn mul(self, scalar: f64) -> Self::Output {
        Self {
            coordinates: [
                self.x() * scalar,
                self.y() * scalar,
                self.z() * scalar,
                self.w(),
            ],
        }
    }
}

impl Div<f64> for Tuple {
    type Output = Tuple;

    fn div(self, scalar: f64) -> Self::Output {
        assert!(scalar != 0.0);
        let coeff = 1.0 / scalar;
        Self {
            coordinates: [
                self.x() * coeff,
                self.y() * coeff,
                self.z() * coeff,
                self.w(),
            ],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_vector_is_a_vector() {
        let vector = Tuple::new_vector(1.0, 2.0, 3.0);
        assert!(vector.is_vector());
    }

    #[test]
    fn test_vector_is_not_a_point() {
        let vector = Tuple::new_vector(1.0, 2.0, 3.0);
        assert!(!vector.is_point());
    }

    #[test]
    fn test_vector_coordinates() {
        let vector = Tuple::new_vector(1.0, 2.0, 3.0);
        assert_eq!(vector, Tuple::new_vector(1.0, 2.0, 3.0));
    }

    #[test]
    fn test_add_vector_and_point() {
        let vector = Tuple::new_vector(1.0, 2.0, 3.0);
        let point = Tuple::new_point(4.0, 5.0, 6.0);
        let result = vector + point;
        assert_eq!(result, Tuple::new_point(5.0, 7.0, 9.0));
    }

    #[test]
    fn test_sub_vector_and_vector() {
        let vector1 = Tuple::new_vector(1.0, 2.0, 3.0);
        let vector2 = Tuple::new_vector(4.0, 5.0, 6.0);
        let result = vector1 - vector2;
        assert_eq!(result, Tuple::new_vector(-3.0, -3.0, -3.0));
    }

    #[test]
    fn test_negate_vector() {
        let vector = Tuple::new_vector(1.0, 2.0, 3.0);
        let result = -vector;
        assert_eq!(result, Tuple::new_vector(-1.0, -2.0, -3.0));
    }

    #[test]
    fn test_mul_vector_by_scalar() {
        let vector = Tuple::new_vector(1.0, 2.0, 3.0);
        let scalar = 2.0;
        let result = vector * scalar;
        assert_eq!(result, Tuple::new_vector(2.0, 4.0, 6.0));
    }

    #[test]
    fn test_div_vector_by_scalar() {
        let vector = Tuple::new_vector(1.0, 2.0, 3.0);
        let scalar = 2.0;
        let result = vector / scalar;
        assert_eq!(result, Tuple::new_vector(0.5, 1.0, 1.5));
    }

    #[test]
    fn test_vector_magnitude() {
        let vector = Tuple::new_vector(1.0, 2.0, 3.0);
        assert_eq!(
            vector.magnitude(),
            (1.0_f64 * 1.0 + 2.0 * 2.0 + 3.0 * 3.0).sqrt()
        );
    }

    #[test]
    fn test_vector_normalization() {
        let vector = Tuple::new_vector(1.0, 2.0, 3.0);
        let normalized = vector.normalize();
        assert_eq!(normalized.magnitude(), 1.0);
    }

    #[test]
    fn test_vector_dot_product() {
        let vector1 = Tuple::new_vector(1.0, 2.0, 3.0);
        let vector2 = Tuple::new_vector(4.0, 5.0, 6.0);
        assert_eq!(vector1.dot(&vector2), 32.0);
    }

    #[test]
    fn test_vector_cross_product() {
        let vector1 = Tuple::new_vector(1.0, 2.0, 3.0);
        let vector2 = Tuple::new_vector(4.0, 5.0, 6.0);
        let result = vector1.cross(&vector2);
        assert_eq!(result, Tuple::new_vector(-3.0, 6.0, -3.0));
    }

    #[test]
    fn test_vector_reflect() {
        let vector = Tuple::new_vector(1.0, -1.0, 0.0);
        let normal = Tuple::new_vector(0.0, 1.0, 0.0);
        let result = vector.reflect(&normal);
        assert!(result.approx_eq(&Tuple::new_vector(1.0, 1.0, 0.0)));
    }

    #[test]
    fn test_vector_reflect_slanted_surface() {
        let vector = Tuple::new_vector(0.0, -1.0, 0.0);
        let normal = Tuple::new_vector((2.0_f64).sqrt() / 2.0, (2.0_f64).sqrt() / 2.0, 0.0);
        let result = vector.reflect(&normal);
        assert!(result.approx_eq(&Tuple::new_vector(1.0, 0.0, 0.0)));
    }

    #[test]
    fn test_point_new() {
        let point = Tuple::new_point(1.0, 2.0, 3.0);
        assert_eq!(point, Tuple::new_point(1.0, 2.0, 3.0));
    }

    #[test]
    fn test_point_is_a_point() {
        let point = Tuple::new_point(1.0, 2.0, 3.0);
        assert!(point.is_point());
    }

    #[test]
    fn test_point_is_not_a_vector() {
        let point = Tuple::new_point(1.0, 2.0, 3.0);
        assert!(!point.is_vector());
    }

    #[test]
    fn test_point_coordinates() {
        let point = Tuple::new_point(1.0, 2.0, 3.0);
        assert_eq!(point, Tuple::new_point(1.0, 2.0, 3.0));
    }

    #[test]
    fn test_add_point_and_vector() {
        let point = Tuple::new_point(1.0, 2.0, 3.0);
        let vector = Tuple::new_vector(4.0, 5.0, 6.0);
        let result = point + vector;
        assert_eq!(result, Tuple::new_point(5.0, 7.0, 9.0));
    }

    #[test]
    fn test_sub_point_and_vector() {
        let point = Tuple::new_point(1.0, 2.0, 3.0);
        let vector = Tuple::new_vector(4.0, 5.0, 6.0);
        let result = point - vector;
        assert!(result.approx_eq(&Tuple::new_point(-3.0, -3.0, -3.0)));
    }

    #[test]
    fn test_sub_point_and_point() {
        let point1 = Tuple::new_point(1.0, 2.0, 3.0);
        let point2 = Tuple::new_point(4.0, 5.0, 6.0);
        let result = point1 - point2;
        assert!(result.approx_eq(&Tuple::new_vector(-3.0, -3.0, -3.0)));
        assert!(result.is_vector());
    }

    #[test]
    fn test_negate_point() {
        let point = Tuple::new_point(1.0, 2.0, 3.0);
        let result = -point;
        assert_eq!(result, Tuple::new_point(-1.0, -2.0, -3.0));
    }
}

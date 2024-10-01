use rt::point::{Point, is_point};
use rt::vector::{Vector, is_vector};

#[test]
fn test_point_is_a_point() {
    let point = Point::new(1.0, 2.0, 3.0);
    assert!(is_point(point.coordinates));
}

#[test]
fn test_vector_is_a_vector() {
    let vector = Vector::new(1.0, 2.0, 3.0);
    assert!(is_vector(vector.coordinates));
}

#[test]
fn test_point_is_not_a_vector() {
    let point = Point::new(1.0, 2.0, 3.0);
    assert!(!is_vector(point.coordinates));
}

#[test]
fn test_vector_is_not_a_point() {
    let vector = Vector::new(1.0, 2.0, 3.0);
    assert!(!is_point(vector.coordinates));
}

#[test]
fn test_point_coordinates() {
    let point = Point::new(1.0, 2.0, 3.0);
    assert_eq!(point.x(), 1.0);
    assert_eq!(point.y(), 2.0);
    assert_eq!(point.z(), 3.0);
}

#[test]
fn test_vector_coordinates() {
    let vector = Vector::new(1.0, 2.0, 3.0);
    assert_eq!(vector.x(), 1.0);
    assert_eq!(vector.y(), 2.0);
    assert_eq!(vector.z(), 3.0);
}

#[test]
fn test_add_point_and_vector() {
    let point = Point::new(1.0, 2.0, 3.0);
    let vector = Vector::new(4.0, 5.0, 6.0);
    let result = point + vector;
    assert_eq!(result.x(), 5.0);
    assert_eq!(result.y(), 7.0);
    assert_eq!(result.z(), 9.0);
}

#[test]
fn test_add_vector_and_point() {
    let vector = Vector::new(1.0, 2.0, 3.0);
    let point = Point::new(4.0, 5.0, 6.0);
    let result = vector + point;
    assert_eq!(result.x(), 5.0);
    assert_eq!(result.y(), 7.0);
    assert_eq!(result.z(), 9.0);
}

#[test]
fn test_sub_point_and_vector() {
    let point = Point::new(1.0, 2.0, 3.0);
    let vector = Vector::new(4.0, 5.0, 6.0);
    let result = point - vector;
    assert_eq!(result.x(), -3.0);
    assert_eq!(result.y(), -3.0);
    assert_eq!(result.z(), -3.0);
}

#[test]
fn test_sub_vector_and_point() {
    let vector = Vector::new(1.0, 2.0, 3.0);
    let point = Point::new(4.0, 5.0, 6.0);
    let result = vector - point;
    assert_eq!(result.x(), -3.0);
    assert_eq!(result.y(), -3.0);
    assert_eq!(result.z(), -3.0);
}

#[test]
fn test_sub_vector_and_vector() {
    let vector1 = Vector::new(1.0, 2.0, 3.0);
    let vector2 = Vector::new(4.0, 5.0, 6.0);
    let result = vector1 - vector2;
    assert_eq!(result.x(), -3.0);
    assert_eq!(result.y(), -3.0);
    assert_eq!(result.z(), -3.0);
}

#[test]
fn test_sub_point_and_point() {
    let point1 = Point::new(1.0, 2.0, 3.0);
    let point2 = Point::new(4.0, 5.0, 6.0);
    let result = point1 - point2;
    assert_eq!(result.x(), -3.0);
    assert_eq!(result.y(), -3.0);
    assert_eq!(result.z(), -3.0);
    assert!(is_vector(result.coordinates));
}

#[test]
fn test_negate_vector() {
    let vector = Vector::new(1.0, 2.0, 3.0);
    let result = -vector;
    assert_eq!(result.x(), -1.0);
    assert_eq!(result.y(), -2.0);
    assert_eq!(result.z(), -3.0);
}

#[test]
fn test_negate_point() {
    let point = Point::new(1.0, 2.0, 3.0);
    let result = -point;
    assert_eq!(result.x(), -1.0);
    assert_eq!(result.y(), -2.0);
    assert_eq!(result.z(), -3.0);
}

#[test]
fn test_mul_vector_by_scalar() {
    let vector = Vector::new(1.0, 2.0, 3.0);
    let scalar = 2.0;
    let result = vector * scalar;
    assert_eq!(result.x(), 2.0);
    assert_eq!(result.y(), 4.0);
    assert_eq!(result.z(), 6.0);
}

#[test]
fn test_div_vector_by_scalar() {
    let vector = Vector::new(1.0, 2.0, 3.0);
    let scalar = 2.0;
    let result = vector / scalar;
    assert_eq!(result.x(), 0.5);
    assert_eq!(result.y(), 1.0);
    assert_eq!(result.z(), 1.5);
}


#[test]
fn test_vector_magnitude() {
    let vector = Vector::new(1.0, 2.0, 3.0);
    assert_eq!(vector.magnitude(), (1.0_f64 * 1.0 + 2.0 * 2.0 + 3.0 * 3.0).sqrt());
}

#[test]
fn test_vector_normalization() {
    let vector = Vector::new(1.0, 2.0, 3.0);
    let normalized = vector.normalize();
    assert_eq!(normalized.magnitude(), 1.0);
}

#[test]
fn test_vector_dot_product() {
    let vector1 = Vector::new(1.0, 2.0, 3.0);
    let vector2 = Vector::new(4.0, 5.0, 6.0);
    assert_eq!(vector1.dot(&vector2), 32.0);
}

#[test]
fn test_vector_cross_product() {
    let vector1 = Vector::new(1.0, 2.0, 3.0);
    let vector2 = Vector::new(4.0, 5.0, 6.0);
    let result = vector1.cross(&vector2);
    assert_eq!(result.x(), -3.0);
    assert_eq!(result.y(), 6.0);
    assert_eq!(result.z(), -3.0);
}
use rt::color::{Color};

const EPSILON: f64 = 1e-5;

#[test]
fn test_add_color() {
	let a = Color::new(0.9, 0.6, 0.75);
	let b = Color::new(0.7, 0.1, 0.25);
	let c = a + b;
	assert!((c.red() - 1.6).abs() < EPSILON);
	assert!((c.green() - 0.7).abs() < EPSILON);
	assert!((c.blue() - 1.0).abs() < EPSILON);
}

#[test]
fn test_sub_color() {
	let a = Color::new(0.9, 0.6, 0.75);
	let b = Color::new(0.7, 0.1, 0.25);
	let c = a - b;
	assert!((c.red() - 0.2).abs() < EPSILON);
	assert!((c.green() - 0.5).abs() < EPSILON);
	assert!((c.blue() - 0.5).abs() < EPSILON);
}

#[test]
fn test_mul_color_scalar() {
	let a = Color::new(0.2, 0.3, 0.4);
	let c = a * 2.0;
	assert!((c.red() - 0.4).abs() < EPSILON);
	assert!((c.green() - 0.6).abs() < EPSILON);
	assert!((c.blue() - 0.8).abs() < EPSILON);
}

#[test]
fn test_mul_color() {
	let a = Color::new(1.0, 0.2, 0.4);
	let b = Color::new(0.9, 1.0, 0.1);
	let c = a * b;
	assert!((c.red() - 0.9).abs() < EPSILON);
	assert!((c.green() - 0.2).abs() < EPSILON);
	assert!((c.blue() - 0.04).abs() < EPSILON);
}

#[test]
fn test_to_u32() {
	let c = Color::new(1.0, 0.2, 0.4);
	let u = c.to_u32();
	assert_eq!(u, 0xFF3366);
}

#[test]
fn test_from_u32() {
	let u = 0xFF3366;
	let c = Color::from_u32(u);
	assert!((c.red() - 1.0).abs() < EPSILON);
	assert!((c.green() - 0.2).abs() < EPSILON);
	assert!((c.blue() - 0.4).abs() < EPSILON);
}


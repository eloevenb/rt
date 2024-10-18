use crate::matrix::Matrix;
use crate::ray::Ray;
use crate::tuple::Tuple;

#[derive(Debug)]
pub struct Camera {
	pub hsize: u32,
	pub vsize: u32,
	pub fov: f64,
	pub transform: Matrix,
	pub pixel_size: f64,
	pub half_width: f64,
	pub half_height: f64
}

impl Camera {
	pub fn new(hsize: u32, vsize: u32, fov: f64) -> Self {
		let half_view = (fov / 2.0).tan();
		let aspect = hsize as f64 / vsize as f64;
		let half_width ;
		let half_height;
		if hsize >= vsize {
			half_width = half_view;
			half_height = half_view / aspect;
		} else {
			half_width = half_view * aspect;
			half_height = half_view;
		}
		Self { 
			hsize,
			vsize,
			fov,
			transform: Matrix::identity(4, 4),
			pixel_size: half_width * 2.0 / hsize as f64,
			half_width,
			half_height
		}
	}

	pub fn ray_for_pixel(&self, px: f64, py: f64) -> Ray {
		let x_offset = (px + 0.5) * self.pixel_size;
		let y_offset = (py + 0.5) * self.pixel_size;

		let world_x = self.half_width - x_offset;
		let world_y = self.half_height - y_offset;

		let transform_inverse = self.transform.inverse();
		let pixel = transform_inverse * Tuple::new_point(world_x, world_y, -1.0);
		let origin = transform_inverse * Tuple::new_point(0.0, 0.0, 0.0);
		let direction = (pixel - origin.clone()).normalize();
		Ray::new(origin, direction)
	}
}

#[cfg(test)]
mod test {
	use super::*;
	use std::f64::consts::PI;
	use crate::approx_eq;

	#[test]
	fn test_camera() {
		let hsize = 160_u32;
		let vsize = 120_u32;
		let fov = PI / 2.0;
		let camera = Camera::new(hsize, vsize, fov);
		assert_eq!(camera.hsize, hsize);
		assert_eq!(camera.vsize, vsize);
		assert_eq!(camera.fov, fov);
		assert_eq!(camera.transform, Matrix::identity(4, 4));
	}

	#[test]
	fn test_camera_horizontal_canvas() {
		let camera = Camera::new(200_u32, 125_u32, PI / 2.0);
		assert!(approx_eq(camera.pixel_size, 0.01));
	}

	#[test]
	fn test_camera_vertical_canvas() {
		let camera = Camera::new(125_u32, 200_u32, PI / 2.0);
		assert!(approx_eq(camera.pixel_size, 0.01));
	}

	#[test]
	fn test_camera_center_ray() {
		let camera = Camera::new(201_u32, 101_u32, PI / 2.0);
		let ray = camera.ray_for_pixel(100.0, 50.0);
		assert!(ray.origin.approx_eq(&Tuple::new_point(0.0, 0.0, 0.0)));
		assert!(ray.direction.approx_eq(&Tuple::new_vector(0.0, 0.0, -1.0)));
	}

	#[test]
	fn test_camera_corner_ray() {
		let camera = Camera::new(201_u32, 101_u32, PI / 2.0);
		let ray = camera.ray_for_pixel(0.0, 0.0);
		assert!(ray.origin.approx_eq(&Tuple::new_point(0.0, 0.0, 0.0)));
		assert!(ray.direction.approx_eq(&Tuple::new_vector(0.66519, 0.33259, -0.66851)));
	}

	#[test]
	fn test_camera_transformed_ray() {
		let mut camera = Camera::new(201_u32, 101_u32, PI / 2.0);
		camera.transform = Matrix::rotation_y(PI / 4.0) * Matrix::translation(0.0, -2.0, 5.0);
		let ray = camera.ray_for_pixel(100.0, 50.0);
		assert!(ray.origin.approx_eq(&Tuple::new_point(0.0, 2.0, -5.0)));
		assert!(ray.direction.approx_eq(&Tuple::new_vector(2.0_f64.sqrt() / 2.0, 0.0, - (2.0_f64.sqrt() / 2.0))));
	}
}
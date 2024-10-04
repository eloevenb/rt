use std::cmp::PartialEq;
use std::ops::Mul;
use crate::constants::EPSILON;
use crate::point::Point;
use crate::vector::Vector;

#[derive(Clone, Copy, Debug)]
pub struct Matrix {
    data: [f64; 16],
	height: usize,
	width: usize,
}

impl Matrix {
	pub fn new(height: usize, width: usize) -> Self {
		Self { data: [0.0; 16], height, width }
	}

	pub fn from_array(data: [f64; 16], height: usize, width: usize) -> Self {
		assert!(data.len() >= height * width, "height * width must be smaller than 16");
		Self { data, height, width }
	}

	pub fn identity(height: usize, width: usize) -> Self {
		let mut matrix = Self::new(height, width);
		for i in 0..height {
			matrix.set(i, i, 1.0);
		}
		matrix
	}

    pub fn get(&self, row: usize, col: usize) -> f64 {
        assert!(row < self.height && col < self.width, "Index out of bounds");
        self.data[row * 4 + col]
    }

    pub fn set(&mut self, row: usize, col: usize, value: f64) {
        assert!(row < self.height && col < self.width, "Index out of bounds");
        self.data[row * self.width + col] = value;
    }

    pub fn height(&self) -> usize {
        self.height
    }

	pub fn width(&self) -> usize {
        self.width
    }

	pub fn transpose(&self) -> Self {
		let mut result = [0.0; 16];
		for i in 0..self.height {
			for j in 0..self.width {
				result[j * self.height + i] = self.data[i * self.width + j];
			}
		}
		Self::from_array(result, self.width, self.height)
	}

	pub fn determinant(&self) -> f64 {
		let mut result = 0.0;
		if self.height == 2 && self.width == 2 {
			result = self.data[0] * self.data[3] - self.data[1] * self.data[2];
		} else {
			for j in 0..self.width {
				result += self.data[j] * self.cofactor(0, j);
			}
		}
		result
	}

	pub fn is_invertible(&self) -> bool {
		self.determinant() != 0.0
	}

	pub fn submatrix(&self, row: usize, col: usize) -> Self {
		assert!(row < self.height && col < self.width, "Row / Col out of bounds");
		let mut result = [0.0; 16];
		for i in 0..(self.height - 1) {
			for j in 0..(self.width - 1) {
				let mut target_row = i;
				let mut target_col = j;
				if i >= row {
					target_row += 1;
				}
				if j >= col {
					target_col += 1;
				}
				result[i * (self.height - 1) + j] = self.data[target_row * self.height + target_col];
			}
		}
		Matrix::from_array(result, self.height - 1, self.width - 1)
	}

	pub fn minor(&self, row: usize, col: usize) -> f64 {
		let sub = self.submatrix(row, col);
		sub.determinant()
	}

	pub fn cofactor(&self, row: usize, col: usize) -> f64 {
		let mut minor = self.minor(row, col);
		if (row + col) % 2 == 1 {
			minor = -minor;
		}
		minor
	}

	pub fn inverse(&self) -> Self {
		let determinant = self.determinant();
		let mut cofactor_matrix = Matrix::new(self.height, self.width);
		for i in 0..self.height {
			for j in 0..self.width {
				cofactor_matrix.set(j, i, self.cofactor(i, j) / determinant);
			}
		}
		cofactor_matrix
	}

	pub fn translation(x: f64, y: f64, z: f64) -> Self {
		let mut matrix = Matrix::identity(4, 4);
		matrix.set(0, 3, x);
		matrix.set(1, 3, y);
		matrix.set(2, 3, z);
		matrix
	}

	pub fn scaling(x: f64, y: f64, z: f64) -> Self {
		let mut matrix = Matrix::identity(4, 4);
		matrix.set(0, 0, x);
		matrix.set(1, 1, y);
		matrix.set(2, 2, z);
		matrix
	}
	
	pub fn rotation_x(radians: f64) -> Self {
		let mut matrix = Matrix::identity(4, 4);
		matrix.set(1, 1, radians.cos());
		matrix.set(1, 2, -radians.sin());
		matrix.set(2, 1, radians.sin());
		matrix.set(2, 2, radians.cos());
		matrix
	}

	pub fn rotation_y(radians: f64) -> Self {
		let mut matrix = Matrix::identity(4, 4);
		matrix.set(0, 0, radians.cos());
		matrix.set(0, 2, radians.sin());
		matrix.set(2, 0, -radians.sin());
		matrix.set(2, 2, radians.cos());
		matrix
	}
	
	pub fn rotation_z(radians: f64) -> Self {
		let mut matrix = Matrix::identity(4, 4);
		matrix.set(0, 0, radians.cos());
		matrix.set(0, 1, -radians.sin());
		matrix.set(1, 0, radians.sin());
		matrix.set(1, 1, radians.cos());
		matrix
	}

	pub fn shearing(xy: f64, xz: f64, yx: f64, yz: f64, zx: f64, zy: f64) -> Self {
		let mut matrix = Matrix::identity(4, 4);
		matrix.set(0, 1, xy);
		matrix.set(0, 2, xz);
		matrix.set(1, 0, yx);
		matrix.set(1, 2, yz);
		matrix.set(2, 0, zx);
		matrix.set(2, 1, zy);
		matrix
	}
}

// allow a tolerance for floating point equality
impl PartialEq for Matrix {
	fn eq(&self, other: &Self) -> bool {
		for i in 0..16 {
			if (self.data[i] - other.data[i]).abs() > EPSILON {
				return false;
			}
		}
		true
	}
}

impl Mul for Matrix {
	type Output = Self;

	fn mul(self, other: Self) -> Self::Output {
		assert!(self.width == other.height, "Matrix sizes must match for multiplication");
		let mut result = [0.0; 16];
		for i in 0..self.height {
			for j in 0..other.width {
				for k in 0..self.width {
					result[i * self.width + j] += self.data[i * self.width + k] * other.data[k * other.width + j];
				}
			}
		}
		Self::from_array(result, self.height, other.width)
	}
}

impl Mul<Point> for Matrix {
    type Output = Point;

    fn mul(self, other: Point) -> Self::Output {
        let mut result = [0.0; 4];
        for i in 0..4 {
            result[i] = self.data[i * 4] * other.coordinates[0]
                      + self.data[i * 4 + 1] * other.coordinates[1]
                      + self.data[i * 4 + 2] * other.coordinates[2]
                      + self.data[i * 4 + 3] * other.coordinates[3];
        }
        // Perform perspective division if w != 1
        if result[3] != 1.0 && result[3] != 0.0 {
            result[0] /= result[3];
            result[1] /= result[3];
            result[2] /= result[3];
        }
        Point::new(result[0], result[1], result[2])
    }
}

impl Mul<Vector> for Matrix {
    type Output = Vector;

    fn mul(self, other: Vector) -> Self::Output {
        let mut result = [0.0; 4];
        for i in 0..4 {
            result[i] = self.data[i * 4] * other.coordinates[0]
                      + self.data[i * 4 + 1] * other.coordinates[1]
                      + self.data[i * 4 + 2] * other.coordinates[2]
                      + self.data[i * 4 + 3] * other.coordinates[3];
        }
        Vector::new(result[0], result[1], result[2])
    }
}

#[cfg(test)]
mod tests {
	use crate::vector::Vector;
	use std::f64::consts::PI;
	use super::*;

	#[test]
	fn test_2x2_matrix() {
		let matrix = Matrix::from_array([1.0, 2.0, 3.0, 4.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], 2, 2);
		assert_eq!(matrix.height(), 2);
		assert_eq!(matrix.width(), 2);
	}

	#[test]
	fn test_3x3_matrix() {
		let matrix = Matrix::from_array([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], 3, 3);
		assert_eq!(matrix.height(), 3);
		assert_eq!(matrix.width(), 3);
	}

	#[test]
	fn test_4x4_matrix() {
		let matrix = Matrix::from_array([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0], 4, 4);
		assert_eq!(matrix.height(), 4);
		assert_eq!(matrix.width(), 4);
	}

	#[test]
	fn test_matrix_get() {
		let matrix = Matrix::from_array([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0], 4, 4);
		assert_eq!(matrix.get(0, 0), 1.0);
	}

	#[test]
	fn test_matrix_set() {
		let mut matrix = Matrix::from_array([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0], 4, 4);
		matrix.set(0, 0, 10.0);
		assert_eq!(matrix.get(0, 0), 10.0);
	}

	#[test]
	fn test_matrix_eq() {
		let matrix_4_1 = Matrix::from_array([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0], 4, 4);
		let matrix_4_2 = Matrix::from_array([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0], 4, 4);

		let matrix_3_1 = Matrix::from_array([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], 3, 3);
		let matrix_3_2 = Matrix::from_array([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], 3, 3);

		let matrix_2_1 = Matrix::from_array([1.0, 2.0, 3.0, 4.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], 2, 2);
		let matrix_2_2 = Matrix::from_array([1.0, 2.0, 3.0, 4.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], 2, 2);

		assert_eq!(matrix_4_1, matrix_4_2);
		assert_eq!(matrix_3_1, matrix_3_2);
		assert_eq!(matrix_2_1, matrix_2_2);
	}

	#[test]
	fn test_matrix_ne() {
		let matrix_4_1 = Matrix::from_array([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0], 4, 4);
		let matrix_4_2 = Matrix::from_array([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 17.0], 4, 4);

		let matrix_3_1 = Matrix::from_array([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], 3, 3);
		let matrix_3_2 = Matrix::from_array([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 10.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], 3, 3);

		let matrix_2_1 = Matrix::from_array([1.0, 2.0, 3.0, 4.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], 2, 2);
		let matrix_2_2 = Matrix::from_array([1.0, 2.0, 3.0, 4.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 5.0], 2, 2);

		assert_ne!(matrix_4_1, matrix_4_2);
		assert_ne!(matrix_3_1, matrix_3_2);
		assert_ne!(matrix_2_1, matrix_2_2);
	}

	#[test]
	fn test_matrix_mul() {
		let matrix_1 = Matrix::from_array([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0], 4, 4);
		let matrix_2 = Matrix::from_array([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0], 4, 4);
		let matrix_3 = matrix_1 * matrix_2;
		assert_eq!(matrix_3.height(), 4);
		assert_eq!(matrix_3.width(), 4);
	}

	#[test]
	fn test_matrix_mul_identity() {
		let matrix_1 = Matrix::from_array([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0], 4, 4);
		let matrix_2 = Matrix::identity(4, 4);
		let matrix_3 = matrix_1 * matrix_2;
		assert_eq!(matrix_3, matrix_1);
	}

	#[test]
	fn test_matrix_mul_zero() {
		let matrix_1 = Matrix::from_array([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], 4, 4);
		let matrix_2 = Matrix::from_array([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0], 4, 4);
		let matrix_3 = matrix_1 * matrix_2;
		assert_eq!(matrix_3, matrix_1);
	}

	#[test]
	fn test_matrix_transpose_identity() {
		let matrix_1 = Matrix::identity(4, 4);
		let matrix_2 = matrix_1.transpose();
		assert_eq!(matrix_2, matrix_1);
	}

	#[test]
	fn test_matrix_transpose_transpose() {
		let matrix_1 = Matrix::from_array([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0], 4, 4);
		let matrix_2 = matrix_1.transpose();
		let matrix_3 = matrix_2.transpose();
		assert_eq!(matrix_3, matrix_1);
	}

	#[test]
	fn test_matrix_transpose() {
		let matrix_1 = Matrix::from_array([1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0], 4, 4);
		let matrix_2 = Matrix::from_array([1.0, 5.0, 9.0, 13.0, 2.0, 6.0, 10.0, 14.0, 3.0, 7.0, 11.0, 15.0, 4.0, 8.0, 12.0, 16.0], 4, 4);
		let matrix_3 = matrix_1.transpose();
		assert_eq!(matrix_3, matrix_2);
	}

	#[test]
	fn test_matrix_determinant_2x2() {
		let matrix = Matrix::from_array([1.0, 5.0, -3.0, 2.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], 2, 2);
		let determinant = matrix.determinant();
		assert_eq!(determinant, 17.0);
	}

	#[test]
	fn test_submatrix_2x2() {
		let matrix = Matrix::from_array([1.0, 5.0, 0.0, -3.0, 2.0, 7.0, 0.0, 6.0, -3.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], 3, 3);
		let submatrix = matrix.submatrix(0, 2);
		let result = Matrix::from_array([-3.0, 2.0, 0.0, 6.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], 2, 2);
		assert_eq!(submatrix, result);
	}

	#[test]
	fn test_minor_3x3() {
		let matrix = Matrix::from_array([3.0, 5.0, 0.0, 2.0, -1.0, -7.0, 6.0, -1.0, 5.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], 3, 3);
		let minor = 25.0;
		assert_eq!(minor, matrix.minor(1, 0));
	}

	#[test]
	fn test_cofactor() {
		let matrix = Matrix::from_array([3.0, 5.0, 0.0, 2.0, -1.0, -7.0, 6.0, -1.0, 5.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], 3, 3);
		let minor_1 = matrix.minor(0, 0);
		let minor_2 = matrix.minor(1, 0);
		let cofactor_1 = matrix.cofactor(0, 0);
		let cofactor_2 = matrix.cofactor(1, 0);
		assert_eq!(minor_1, -12.0);
		assert_eq!(cofactor_1, -12.0);
		assert_eq!(minor_2, 25.0);
		assert_eq!(cofactor_2, -25.0);
	}

	#[test]
	fn test_matrix_determinant_3x3() {
		let matrix = Matrix::from_array([1.0, 2.0, 6.0, -5.0, 8.0, -4.0, 2.0, 6.0, 4.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], 3, 3);
		let cofactor_1 = matrix.cofactor(0, 0);
		let cofactor_2 = matrix.cofactor(0, 1);
		let cofactor_3 = matrix.cofactor(0, 2);
		let determinant = matrix.determinant();
		assert_eq!(cofactor_1, 56.0);
		assert_eq!(cofactor_2, 12.0);
		assert_eq!(cofactor_3, -46.0);
		assert_eq!(determinant, -196.0);
	}

	#[test]
	fn test_matrix_determinant_4x4() {
		let matrix = Matrix::from_array([-2.0, -8.0, 3.0, 5.0, -3.0, 1.0, 7.0, 3.0, 1.0, 2.0, -9.0, 6.0, -6.0, 7.0, 7.0, -9.0], 4, 4);
		let cofactor_1 = matrix.cofactor(0, 0);
		let cofactor_2 = matrix.cofactor(0, 1);
		let cofactor_3 = matrix.cofactor(0, 2);
		let cofactor_4 = matrix.cofactor(0, 3);
		let determinant = matrix.determinant();
		assert_eq!(cofactor_1, 690.0);
		assert_eq!(cofactor_2,447.0);
		assert_eq!(cofactor_3, 210.0);
		assert_eq!(cofactor_4, 51.0);
		assert_eq!(determinant, -4071.0);
	}

	#[test]
	fn test_is_invertible_matrix() {
		let invertible_array = [
			6.0, 4.0, 4.0, 4.0,
			5.0, 5.0, 7.0, 6.0,
			4.0, -9.0, 3.0, -7.0,
			9.0, 1.0, 7.0, -6.0
		];
		let not_invertible_array = [
			-4.0, 2.0, -2.0, -3.0,
			9.0, 6.0, 2.0, 6.0,
			0.0, -5.0, 1.0, -5.0,
			0.0, 0.0, 0.0, 0.0
		];
		let invertible_matrix = Matrix::from_array(invertible_array, 4, 4);
		let not_invertible_matrix = Matrix::from_array(not_invertible_array, 4, 4);
		assert_eq!(invertible_matrix.determinant(), -2120.0);
		assert_eq!(invertible_matrix.is_invertible(), true);
		assert_eq!(not_invertible_matrix.determinant(), 0.0);
		assert_eq!(not_invertible_matrix.is_invertible(), false);
	}

	#[test]
	fn test_invert_matrix() {
		let matrix_array = [
			-5.0, 2.0, 6.0, -8.0,
			1.0, -5.0, 1.0, 8.0,
			7.0, 7.0, -6.0, -7.0,
			1.0, -3.0, 7.0, 4.0
		];
		let matrix_array_2 = [
			0.21805, 0.45113, 0.24060, -0.04511,
			-0.80827, -1.45677, -0.44361, 0.52068,
			-0.07895, -0.22368, -0.05263, 0.19737,
			-0.52256, -0.81391, -0.30075, 0.30639
		];
		let matrix = Matrix::from_array(matrix_array, 4, 4);
		let matrix_2 = Matrix::from_array(matrix_array_2, 4, 4);
		let inverse = matrix.inverse();
		assert_eq!(matrix.determinant(), 532.0);
		assert_eq!(matrix.cofactor(2, 3), -160.0);
		assert_eq!(inverse.get(3, 2), -160.0 / 532.0);
		assert_eq!(matrix.cofactor(3, 2), 105.0);
		assert_eq!(inverse.get(2, 3), 105.0 / 532.0);
		assert_eq!(matrix.inverse(), matrix_2);
	}

	#[test]
	fn test_invert_matrix_2() {
		let matrix_a = Matrix::from_array(
			[
				3.0, -9.0, 7.0, 3.0,
				3.0, -8.0, 2.0, -9.0,
				-4.0, 4.0, 4.0, 1.0,
				-6.0, 5.0, -1.0, 1.0
			],
			4,
			4
		);
		let matrix_b = Matrix::from_array(
			[
				8.0, 2.0, 2.0, 2.0,
				3.0, -1.0, 7.0, 0.0,
				7.0, 0.0, 5.0, 4.0,
				6.0, -2.0, 0.0, 5.0
			],
			4,
			4
		);
		let matrix_c = matrix_a * matrix_b;
		assert_eq!(matrix_b.is_invertible(), true);
		assert_eq!(matrix_a, matrix_c * matrix_b.inverse());
	}

	#[test]
	fn test_invert_identity() {
		let matrix = Matrix::identity(4, 4);
		let inverse = matrix.inverse();
		assert_eq!(inverse, matrix);
	}

	#[test]
	fn test_translate_point() {
		let transform = Matrix::translation(5.0, -3.0, 2.0);
		let point = Point::new(-3.0, 4.0, 5.0);
		let result = Point::new(2.0, 1.0, 7.0);
		assert_eq!(transform * point, result);
	}

	#[test]
	fn test_translate_point_inverse() {
		let transform = Matrix::translation(5.0, -3.0, 2.0);
		let inverse = transform.inverse();
		let point = Point::new(-3.0, 4.0, 5.0);
		assert_eq!(inverse * point, Point::new(-8.0, 7.0, 3.0));
	}

	#[test]
	fn test_translate_vector() {
		let transform = Matrix::translation(5.0, -3.0, 2.0);
		let vector = Vector::new(-3.0, 4.0, 5.0);
		assert_eq!(transform * vector, vector);
	}

	#[test]
	fn test_scaling_point() {
		let transform = Matrix::scaling(2.0, 3.0, 4.0);
		let point = Point::new(-4.0, 6.0, 8.0);
		let result = Point::new(-8.0, 18.0, 32.0);
		assert_eq!(transform * point, result);
	}

	#[test]
	fn test_scaling_vector() {
		let transform = Matrix::scaling(2.0, 3.0, 4.0);
		let vector = Vector::new(-4.0, 6.0, 8.0);
		let result = Vector::new(-8.0, 18.0, 32.0);
		assert_eq!(transform * vector, result);
	}

	#[test]
	fn test_scaling_inverse() {
		let transform = Matrix::scaling(2.0, 3.0, 4.0);
		let inverse = transform.inverse();
		let vector = Vector::new(-4.0, 6.0, 8.0);
		assert_eq!(inverse * vector, Vector::new(-2.0, 2.0, 2.0));
	}

	#[test]
	fn test_reflection() {
		let transform = Matrix::scaling(-1.0, 1.0, 1.0);
		let point = Point::new(2.0, 3.0, 4.0);
		assert_eq!(transform * point, Point::new(-2.0, 3.0, 4.0));
	}

	#[test]
	fn test_rotation_x() {
		let point = Point::new(0.0, 1.0, 0.0);
		let half_quarter = Matrix::rotation_x(PI / 4.0);
		let full_quarter = Matrix::rotation_x(PI / 2.0);
		assert_eq!(half_quarter * point, Point::new(0.0, 2_f64.sqrt() / 2.0, 2_f64.sqrt() / 2.0));
		assert_eq!(full_quarter * point, Point::new(0.0, 0.0, 1.0));
	}

	#[test]
	fn test_inverse_rotation_x() {
		let point = Point::new(0.0, 1.0, 0.0);
		let half_quarter = Matrix::rotation_x(PI / 4.0);
		let inverse = half_quarter.inverse();
		assert_eq!(inverse * point, Point::new(0.0, 2_f64.sqrt() / 2.0, -2_f64.sqrt() / 2.0));
	}

	#[test]
	fn test_rotation_y() {
		let point = Point::new(0.0, 0.0, 1.0);
		let half_quarter = Matrix::rotation_y(PI / 4.0);
		let full_quarter = Matrix::rotation_y(PI / 2.0);
		assert_eq!(half_quarter * point, Point::new(2_f64.sqrt() / 2.0, 0.0, 2_f64.sqrt() / 2.0));
		assert_eq!(full_quarter * point, Point::new(1.0, 0.0, 0.0));
	}

	#[test]
	fn test_rotation_z() {
		let point = Point::new(0.0, 1.0, 0.0);
		let half_quarter = Matrix::rotation_z(PI / 4.0);
		let full_quarter = Matrix::rotation_z(PI / 2.0);
		assert_eq!(half_quarter * point, Point::new(-2_f64.sqrt() / 2.0, 2_f64.sqrt() / 2.0, 0.0));
		assert_eq!(full_quarter * point, Point::new(-1.0, 0.0, 0.0));
	}
	
	#[test]
	fn test_shearing() {
		let point = Point::new(2.0, 3.0, 4.0);
		let transform = Matrix::shearing(1.0, 0.0, 0.0, 0.0, 0.0, 0.0);
		assert_eq!(transform * point, Point::new(5.0, 3.0, 4.0));
	}

	#[test]
	fn test_chaining() {
		let point = Point::new(1.0, 0.0, 1.0);
		let a = Matrix::rotation_x(PI / 2.0);
		let b = Matrix::scaling(5.0, 5.0, 5.0);
		let c = Matrix::translation(10.0, 5.0, 7.0);
		let p2 = a * point;
		assert_eq!(p2, Point::new(1.0, -1.0, 0.0));
		let p3 = b * p2;
		assert_eq!(p3, Point::new(5.0, -5.0, 0.0));
		let p4 = c * p3;
		assert_eq!(p4, Point::new(15.0, 0.0, 7.0));
	}
}
use crate::constants::EPSILON;
use crate::tuple::Tuple;
use std::cmp::PartialEq;
use std::ops::Mul;

#[derive(Clone, Copy, Debug)]
pub struct Matrix {
    pub data: [f64; 16],
    pub height: usize,
    pub width: usize,
}

impl Matrix {
    pub fn new(height: usize, width: usize) -> Self {
        Self {
            data: [0.0; 16],
            height,
            width,
        }
    }

    pub fn from_array(data: [f64; 16], height: usize, width: usize) -> Self {
        assert!(
            data.len() >= height * width,
            "height * width must be smaller than 16"
        );
        Self {
            data,
            height,
            width,
        }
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
        Self {
            data: result,
            height: self.width,
            width: self.height,
        }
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
        assert!(
            row < self.height && col < self.width,
            "Row / Col out of bounds"
        );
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
                result[i * (self.height - 1) + j] =
                    self.data[target_row * self.height + target_col];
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
        let [a, b, c, d, e, f, g, h, i, j, k, l, m, n, o, p] = self.data;

        let mut out = [
            f * k * p - f * o * l - g * j * p + g * n * l + h * j * o - h * n * k,
            -b * k * p + b * o * l + c * j * p - c * n * l - d * j * o + d * n * k,
            b * g * p - b * o * h - c * f * p + c * n * h + d * f * o - d * n * g,
            -b * g * l + b * k * h + c * f * l - c * j * h - d * f * k + d * j * g,
            -e * k * p + e * o * l + g * i * p - g * m * l - h * i * o + h * m * k,
            a * k * p - a * o * l - c * i * p + c * m * l + d * i * o - d * m * k,
            -a * g * p + a * o * h + c * e * p - c * m * h - d * e * o + d * m * g,
            a * g * l - a * k * h - c * e * l + c * i * h + d * e * k - d * i * g,
            e * j * p - e * n * l - f * i * p + f * m * l + h * i * n - h * m * j,
            -a * j * p + a * n * l + b * i * p - b * m * l - d * i * n + d * m * j,
            a * f * p - a * n * h - b * e * p + b * m * h + d * e * n - d * m * f,
            -a * f * l + a * j * h + b * e * l - b * i * h - d * e * j + d * i * f,
            -e * j * o + e * n * k + f * i * o - f * m * k - g * i * n + g * m * j,
            a * j * o - a * n * k - b * i * o + b * m * k + c * i * n - c * m * j,
            -a * f * o + a * n * g + b * e * o - b * m * g - c * e * n + c * m * f,
            a * f * k - a * j * g - b * e * k + b * i * g + c * e * j - c * i * f,
        ];

        let det = a * out[0] + e * out[1] + i * out[2] + m * out[3];
        assert_ne!(det, 0.0);
        let inv_det = 1.0 / det;
        for y in 0..4 {
            for x in 0..4 {
                out[y * 4 + x] *= inv_det;
            }
        }
        Matrix::from_array(out, 4, 4)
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

    pub fn view_transform(from: &Tuple, to: &Tuple, up: &Tuple) -> Self {
        let forward = (to.clone() - from.clone()).normalize();
        let left = forward.cross(&up.normalize());
        let true_up = left.cross(&forward);
        let matrix = Matrix::from_array(
            [
                left.x(),
                left.y(),
                left.z(),
                0.0,
                true_up.x(),
                true_up.y(),
                true_up.z(),
                0.0,
                -(forward.x()),
                -(forward.y()),
                -(forward.z()),
                0.0,
                0.0,
                0.0,
                0.0,
                1.0,
            ],
            4,
            4,
        );
        matrix * Matrix::translation(-from.x(), -from.y(), -from.z())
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
        assert!(
            self.width == other.height,
            "Matrix sizes must match for multiplication"
        );
        let mut result = [0.0; 16];
        for i in 0..self.height {
            for j in 0..other.width {
                for k in 0..self.width {
                    result[i * self.width + j] +=
                        self.data[i * self.width + k] * other.data[k * other.width + j];
                }
            }
        }
        Self::from_array(result, self.height, other.width)
    }
}

impl Mul<Tuple> for Matrix {
    type Output = Tuple;

    fn mul(self, other: Tuple) -> Self::Output {
        Tuple::new(
            self.data[0] * other.coordinates[0]
                + self.data[1] * other.coordinates[1]
                + self.data[2] * other.coordinates[2]
                + self.data[3] * other.coordinates[3],
            self.data[4] * other.coordinates[0]
                + self.data[5] * other.coordinates[1]
                + self.data[6] * other.coordinates[2]
                + self.data[7] * other.coordinates[3],
            self.data[8] * other.coordinates[0]
                + self.data[9] * other.coordinates[1]
                + self.data[10] * other.coordinates[2]
                + self.data[11] * other.coordinates[3],
            self.data[12] * other.coordinates[0]
                + self.data[13] * other.coordinates[1]
                + self.data[14] * other.coordinates[2]
                + self.data[15] * other.coordinates[3],
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::PI;

    #[test]
    fn test_2x2_matrix() {
        let matrix = Matrix::from_array(
            [
                1.0, 2.0, 3.0, 4.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
            ],
            2,
            2,
        );
        assert_eq!(matrix.height(), 2);
        assert_eq!(matrix.width(), 2);
    }

    #[test]
    fn test_3x3_matrix() {
        let matrix = Matrix::from_array(
            [
                1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
            ],
            3,
            3,
        );
        assert_eq!(matrix.height(), 3);
        assert_eq!(matrix.width(), 3);
    }

    #[test]
    fn test_4x4_matrix() {
        let matrix = Matrix::from_array(
            [
                1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0,
                16.0,
            ],
            4,
            4,
        );
        assert_eq!(matrix.height(), 4);
        assert_eq!(matrix.width(), 4);
    }

    #[test]
    fn test_matrix_get() {
        let matrix = Matrix::from_array(
            [
                1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0,
                16.0,
            ],
            4,
            4,
        );
        assert_eq!(matrix.get(0, 0), 1.0);
    }

    #[test]
    fn test_matrix_set() {
        let mut matrix = Matrix::from_array(
            [
                1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0,
                16.0,
            ],
            4,
            4,
        );
        matrix.set(0, 0, 10.0);
        assert_eq!(matrix.get(0, 0), 10.0);
    }

    #[test]
    fn test_matrix_eq() {
        let matrix_4_1 = Matrix::from_array(
            [
                1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0,
                16.0,
            ],
            4,
            4,
        );
        let matrix_4_2 = Matrix::from_array(
            [
                1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0,
                16.0,
            ],
            4,
            4,
        );

        let matrix_3_1 = Matrix::from_array(
            [
                1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
            ],
            3,
            3,
        );
        let matrix_3_2 = Matrix::from_array(
            [
                1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
            ],
            3,
            3,
        );

        let matrix_2_1 = Matrix::from_array(
            [
                1.0, 2.0, 3.0, 4.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
            ],
            2,
            2,
        );
        let matrix_2_2 = Matrix::from_array(
            [
                1.0, 2.0, 3.0, 4.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
            ],
            2,
            2,
        );

        assert_eq!(matrix_4_1, matrix_4_2);
        assert_eq!(matrix_3_1, matrix_3_2);
        assert_eq!(matrix_2_1, matrix_2_2);
    }

    #[test]
    fn test_matrix_ne() {
        let matrix_4_1 = Matrix::from_array(
            [
                1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0,
                16.0,
            ],
            4,
            4,
        );
        let matrix_4_2 = Matrix::from_array(
            [
                1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0,
                17.0,
            ],
            4,
            4,
        );

        let matrix_3_1 = Matrix::from_array(
            [
                1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
            ],
            3,
            3,
        );
        let matrix_3_2 = Matrix::from_array(
            [
                1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 10.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
            ],
            3,
            3,
        );

        let matrix_2_1 = Matrix::from_array(
            [
                1.0, 2.0, 3.0, 4.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
            ],
            2,
            2,
        );
        let matrix_2_2 = Matrix::from_array(
            [
                1.0, 2.0, 3.0, 4.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 5.0,
            ],
            2,
            2,
        );

        assert_ne!(matrix_4_1, matrix_4_2);
        assert_ne!(matrix_3_1, matrix_3_2);
        assert_ne!(matrix_2_1, matrix_2_2);
    }

    #[test]
    fn test_matrix_mul() {
        let matrix_1 = Matrix::from_array(
            [
                1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0,
                16.0,
            ],
            4,
            4,
        );
        let matrix_2 = Matrix::from_array(
            [
                1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0,
                16.0,
            ],
            4,
            4,
        );
        let matrix_3 = matrix_1 * matrix_2;
        assert_eq!(matrix_3.height(), 4);
        assert_eq!(matrix_3.width(), 4);
    }

    #[test]
    fn test_matrix_mul_identity() {
        let matrix_1 = Matrix::from_array(
            [
                1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0,
                16.0,
            ],
            4,
            4,
        );
        let matrix_2 = Matrix::identity(4, 4);
        let matrix_3 = matrix_1 * matrix_2;
        assert_eq!(matrix_3, matrix_1);
    }

    #[test]
    fn test_matrix_mul_zero() {
        let matrix_1 = Matrix::from_array(
            [
                0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
            ],
            4,
            4,
        );
        let matrix_2 = Matrix::from_array(
            [
                1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0,
                16.0,
            ],
            4,
            4,
        );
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
        let matrix_1 = Matrix::from_array(
            [
                1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0,
                16.0,
            ],
            4,
            4,
        );
        let matrix_2 = matrix_1.transpose();
        let matrix_3 = matrix_2.transpose();
        assert_eq!(matrix_3, matrix_1);
    }

    #[test]
    fn test_matrix_transpose() {
        let matrix_1 = Matrix::from_array(
            [
                1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0,
                16.0,
            ],
            4,
            4,
        );
        let matrix_2 = Matrix::from_array(
            [
                1.0, 5.0, 9.0, 13.0, 2.0, 6.0, 10.0, 14.0, 3.0, 7.0, 11.0, 15.0, 4.0, 8.0, 12.0,
                16.0,
            ],
            4,
            4,
        );
        let matrix_3 = matrix_1.transpose();
        assert_eq!(matrix_3, matrix_2);
    }

    #[test]
    fn test_matrix_determinant_2x2() {
        let matrix = Matrix::from_array(
            [
                1.0, 5.0, -3.0, 2.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
            ],
            2,
            2,
        );
        let determinant = matrix.determinant();
        assert_eq!(determinant, 17.0);
    }

    #[test]
    fn test_submatrix_2x2() {
        let matrix = Matrix::from_array(
            [
                1.0, 5.0, 0.0, -3.0, 2.0, 7.0, 0.0, 6.0, -3.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
            ],
            3,
            3,
        );
        let submatrix = matrix.submatrix(0, 2);
        let result = Matrix::from_array(
            [
                -3.0, 2.0, 0.0, 6.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
            ],
            2,
            2,
        );
        assert_eq!(submatrix, result);
    }

    #[test]
    fn test_minor_3x3() {
        let matrix = Matrix::from_array(
            [
                3.0, 5.0, 0.0, 2.0, -1.0, -7.0, 6.0, -1.0, 5.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
            ],
            3,
            3,
        );
        let minor = 25.0;
        assert_eq!(minor, matrix.minor(1, 0));
    }

    #[test]
    fn test_cofactor() {
        let matrix = Matrix::from_array(
            [
                3.0, 5.0, 0.0, 2.0, -1.0, -7.0, 6.0, -1.0, 5.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
            ],
            3,
            3,
        );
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
        let matrix = Matrix::from_array(
            [
                1.0, 2.0, 6.0, -5.0, 8.0, -4.0, 2.0, 6.0, 4.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
            ],
            3,
            3,
        );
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
        let matrix = Matrix::from_array(
            [
                -2.0, -8.0, 3.0, 5.0, -3.0, 1.0, 7.0, 3.0, 1.0, 2.0, -9.0, 6.0, -6.0, 7.0, 7.0,
                -9.0,
            ],
            4,
            4,
        );
        let cofactor_1 = matrix.cofactor(0, 0);
        let cofactor_2 = matrix.cofactor(0, 1);
        let cofactor_3 = matrix.cofactor(0, 2);
        let cofactor_4 = matrix.cofactor(0, 3);
        let determinant = matrix.determinant();
        assert_eq!(cofactor_1, 690.0);
        assert_eq!(cofactor_2, 447.0);
        assert_eq!(cofactor_3, 210.0);
        assert_eq!(cofactor_4, 51.0);
        assert_eq!(determinant, -4071.0);
    }

    #[test]
    fn test_is_invertible_matrix() {
        let invertible_array = [
            6.0, 4.0, 4.0, 4.0, 5.0, 5.0, 7.0, 6.0, 4.0, -9.0, 3.0, -7.0, 9.0, 1.0, 7.0, -6.0,
        ];
        let not_invertible_array = [
            -4.0, 2.0, -2.0, -3.0, 9.0, 6.0, 2.0, 6.0, 0.0, -5.0, 1.0, -5.0, 0.0, 0.0, 0.0, 0.0,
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
            -5.0, 2.0, 6.0, -8.0, 1.0, -5.0, 1.0, 8.0, 7.0, 7.0, -6.0, -7.0, 1.0, -3.0, 7.0, 4.0,
        ];
        let matrix_array_2 = [
            0.21805, 0.45113, 0.24060, -0.04511, -0.80827, -1.45677, -0.44361, 0.52068, -0.07895,
            -0.22368, -0.05263, 0.19737, -0.52256, -0.81391, -0.30075, 0.30639,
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
                3.0, -9.0, 7.0, 3.0, 3.0, -8.0, 2.0, -9.0, -4.0, 4.0, 4.0, 1.0, -6.0, 5.0, -1.0,
                1.0,
            ],
            4,
            4,
        );
        let matrix_b = Matrix::from_array(
            [
                8.0, 2.0, 2.0, 2.0, 3.0, -1.0, 7.0, 0.0, 7.0, 0.0, 5.0, 4.0, 6.0, -2.0, 0.0, 5.0,
            ],
            4,
            4,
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
        let point = Tuple::new_point(-3.0, 4.0, 5.0);
        let result = Tuple::new_point(2.0, 1.0, 7.0);
        assert!((transform * point).approx_eq(&result));
    }

    #[test]
    fn test_translate_point_inverse() {
        let transform = Matrix::translation(5.0, -3.0, 2.0);
        let inverse = transform.inverse();
        let point = Tuple::new_point(-3.0, 4.0, 5.0);
        assert!((inverse * point).approx_eq(&Tuple::new_point(-8.0, 7.0, 3.0)));
    }

    #[test]
    fn test_translate_vector() {
        let transform = Matrix::translation(5.0, -3.0, 2.0);
        let vector = Tuple::new_vector(-3.0, 4.0, 5.0);
        assert!((transform * vector.clone()).approx_eq(&vector));
    }

    #[test]
    fn test_scaling_point() {
        let transform = Matrix::scaling(2.0, 3.0, 4.0);
        let point = Tuple::new_point(-4.0, 6.0, 8.0);
        let result = Tuple::new_point(-8.0, 18.0, 32.0);
        assert!((transform * point).approx_eq(&result));
    }

    #[test]
    fn test_scaling_vector() {
        let transform = Matrix::scaling(2.0, 3.0, 4.0);
        let vector = Tuple::new_vector(-4.0, 6.0, 8.0);
        let result = Tuple::new_vector(-8.0, 18.0, 32.0);
        assert!((transform * vector).approx_eq(&result));
    }

    #[test]
    fn test_scaling_inverse() {
        let transform = Matrix::scaling(2.0, 3.0, 4.0);
        let inverse = transform.inverse();
        let vector = Tuple::new_vector(-4.0, 6.0, 8.0);
        assert!((inverse * vector).approx_eq(&Tuple::new_vector(-2.0, 2.0, 2.0)));
    }

    #[test]
    fn test_reflection() {
        let transform = Matrix::scaling(-1.0, 1.0, 1.0);
        let point = Tuple::new_point(2.0, 3.0, 4.0);
        assert!((transform * point).approx_eq(&Tuple::new_point(-2.0, 3.0, 4.0)));
    }

    #[test]
    fn test_rotation_x() {
        let point = Tuple::new_point(0.0, 1.0, 0.0);
        let half_quarter = Matrix::rotation_x(PI / 4.0);
        let full_quarter = Matrix::rotation_x(PI / 2.0);
        assert!((half_quarter * point.clone()).approx_eq(&Tuple::new_point(
            0.0,
            2_f64.sqrt() / 2.0,
            2_f64.sqrt() / 2.0
        )));
        assert!((full_quarter * point.clone()).approx_eq(&Tuple::new_point(0.0, 0.0, 1.0)));
    }

    #[test]
    fn test_inverse_rotation_x() {
        let point = Tuple::new_point(0.0, 1.0, 0.0);
        let half_quarter = Matrix::rotation_x(PI / 4.0);
        let inverse = half_quarter.inverse();
        assert!((inverse * point.clone()).approx_eq(&Tuple::new_point(
            0.0,
            2_f64.sqrt() / 2.0,
            -2_f64.sqrt() / 2.0
        )));
    }

    #[test]
    fn test_rotation_y() {
        let point = Tuple::new_point(0.0, 0.0, 1.0);
        let half_quarter = Matrix::rotation_y(PI / 4.0);
        let full_quarter = Matrix::rotation_y(PI / 2.0);
        assert!((half_quarter * point.clone()).approx_eq(&Tuple::new_point(
            2_f64.sqrt() / 2.0,
            0.0,
            2_f64.sqrt() / 2.0
        )));
        assert!((full_quarter * point.clone()).approx_eq(&Tuple::new_point(1.0, 0.0, 0.0)));
    }

    #[test]
    fn test_rotation_z() {
        let point = Tuple::new_point(0.0, 1.0, 0.0);
        let half_quarter = Matrix::rotation_z(PI / 4.0);
        let full_quarter = Matrix::rotation_z(PI / 2.0);
        assert!((half_quarter * point.clone()).approx_eq(&Tuple::new_point(
            -2_f64.sqrt() / 2.0,
            2_f64.sqrt() / 2.0,
            0.0
        )));
        assert!((full_quarter * point.clone()).approx_eq(&Tuple::new_point(-1.0, 0.0, 0.0)));
    }

    #[test]
    fn test_shearing() {
        let point = Tuple::new_point(2.0, 3.0, 4.0);
        let transform = Matrix::shearing(1.0, 0.0, 0.0, 0.0, 0.0, 0.0);
        assert!((transform * point.clone()).approx_eq(&Tuple::new_point(5.0, 3.0, 4.0)));
    }

    #[test]
    fn test_chaining() {
        let point = Tuple::new_point(1.0, 0.0, 1.0);
        let a = Matrix::rotation_x(PI / 2.0);
        let b = Matrix::scaling(5.0, 5.0, 5.0);
        let c = Matrix::translation(10.0, 5.0, 7.0);
        let p2 = a * point;
        assert!(p2.approx_eq(&Tuple::new_point(1.0, -1.0, 0.0)));
        let p3 = b * p2;
        assert!(p3.approx_eq(&Tuple::new_point(5.0, -5.0, 0.0)));
        let p4 = c * p3;
        assert!(p4.approx_eq(&Tuple::new_point(15.0, 0.0, 7.0)));
    }

    #[test]
    fn test_view_transform_default_orientation() {
        let from = Tuple::new_point(0.0, 0.0, 0.0);
        let to = Tuple::new_point(0.0, 0.0, -1.0);
        let up = Tuple::new_vector(0.0, 1.0, 0.0);
        assert_eq!(
            Matrix::view_transform(&from, &to, &up),
            Matrix::identity(4, 4)
        );
    }

    #[test]
    fn test_view_transform_positive_z() {
        let from = Tuple::new_point(0.0, 0.0, 0.0);
        let to = Tuple::new_point(0.0, 0.0, 1.0);
        let up = Tuple::new_vector(0.0, 1.0, 0.0);
        assert_eq!(
            Matrix::view_transform(&from, &to, &up),
            Matrix::scaling(-1.0, 1.0, -1.0)
        );
    }

    #[test]
    fn test_view_transform_moves_world() {
        let from = Tuple::new_point(0.0, 0.0, 8.0);
        let to = Tuple::new_point(0.0, 0.0, 0.0);
        let up = Tuple::new_vector(0.0, 1.0, 0.0);
        assert_eq!(
            Matrix::view_transform(&from, &to, &up),
            Matrix::translation(0.0, 0.0, -8.0)
        );
    }

    #[test]
    fn test_view_transformation() {
        let from = Tuple::new_point(1.0, 3.0, 2.0);
        let to = Tuple::new_point(4.0, -2.0, 8.0);
        let up = Tuple::new_vector(1.0, 1.0, 0.0);
        assert_eq!(
            Matrix::view_transform(&from, &to, &up),
            Matrix::from_array(
                [
                    -0.50709, 0.50709, 0.67612, -2.36643, 0.76772, 0.60609, 0.12122, -2.82843,
                    -0.35857, 0.59761, -0.71714, 0.00000, 0.00000, 0.00000, 0.00000, 1.00000
                ],
                4,
                4
            )
        );
    }
}

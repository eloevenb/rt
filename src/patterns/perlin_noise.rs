use super::Pattern;
use crate::color::Color;
use crate::matrix::Matrix;
use crate::tuple::Tuple;
use noise::{NoiseFn, Perlin};

#[derive(Debug)]
pub struct PerlinNoisePattern {
    transform: Matrix,
    pattern: Box<dyn Pattern>,
    noise: Perlin,
    frequency: f64,
}

impl PerlinNoisePattern {
    pub fn new(pattern: Box<dyn Pattern>, frequency: f64, seed: u32) -> PerlinNoisePattern {
        Self {
            transform: Matrix::identity(4, 4),
            pattern,
            noise: Perlin::new(seed),
            frequency,
        }
    }

    pub fn new_with_transform(
        pattern: Box<dyn Pattern>,
        frequency: f64,
        seed: u32,
        transform: Matrix,
    ) -> PerlinNoisePattern {
        Self {
            transform,
            pattern,
            noise: Perlin::new(seed),
            frequency,
        }
    }
}

impl Clone for PerlinNoisePattern {
    fn clone(&self) -> Self {
        Self {
            transform: self.transform.clone(),
            pattern: self.pattern.clone_box(),
            noise: self.noise.clone(),
            frequency: self.frequency,
        }
    }
}

impl Pattern for PerlinNoisePattern {
    fn clone_box(&self) -> Box<dyn Pattern> {
        Box::new(self.clone())
    }

    fn pattern_at(&self, point: &Tuple) -> Color {
        let mut noisy_point = point.clone();

        let noise_value_x = self
            .noise
            .get([noisy_point.x(), noisy_point.y(), noisy_point.z()]);
        let noise_value_y = self
            .noise
            .get([noisy_point.y(), noisy_point.z(), noisy_point.x()]);
        let noise_value_z = self
            .noise
            .get([noisy_point.z(), noisy_point.x(), noisy_point.y()]);
        let jitter_amount = 0.5 * self.frequency;

        noisy_point.coordinates[0] += noise_value_x * jitter_amount;
        noisy_point.coordinates[1] += noise_value_y * jitter_amount;
        noisy_point.coordinates[2] += noise_value_z * jitter_amount;

        self.pattern.pattern_at(&noisy_point)
    }

    fn get_transform(&self) -> &Matrix {
        &self.transform
    }

    fn set_transform(&mut self, transform: Matrix) {
        self.transform = transform
    }
}

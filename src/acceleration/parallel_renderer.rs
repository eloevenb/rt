use rayon::prelude::*;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use crate::canvas::Canvas;
use crate::camera::Camera;
use crate::world::World;
use crate::color::Color;

pub struct ParallelRenderer {
    pub num_threads: Option<usize>
}

impl ParallelRenderer {
    pub fn new(num_threads: Option<usize>) -> Self {
        // Configure thread pool if specific number requested
        if let Some(num_threads) = num_threads {
            rayon::ThreadPoolBuilder::new()
                .num_threads(num_threads)
                .build_global()
                .unwrap();
        }
        
        Self { num_threads }
    }

    pub fn render(&self, camera: &Camera, world: Arc<World>) -> Canvas {
        let mut canvas = Canvas::new(camera.hsize, camera.vsize);
        // Create iterator of pixel coordinates
        let pixels: Vec<(usize, usize)> = (0..camera.vsize)
            .flat_map(|y| (0..camera.hsize).map(move |x| (x, y)))
            .collect();

        let colors: Vec<(usize, usize, Color)> = pixels
            .par_iter()  // Parallel iterator from rayon
            .map(|(x, y)| {
                let ray = camera.ray_for_pixel(*x, *y);
                let color = world.color_at(&ray, camera.max_reflections);
                (*x, *y, color)
            })
            .collect();

        for (x, y, color) in colors {
            canvas.write_pixel(x, y, color.to_u32());
        }

        canvas
    }
}
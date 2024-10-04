pub struct Canvas {
	pixels: Vec<u32>,
	width: usize,
	height: usize
}

impl Canvas {
	pub fn new(width: usize, height: usize) -> Self {
		Canvas {
			pixels: vec![0; width * height],
			width,
			height
		}
	}

	pub fn width(&self) -> usize {
		self.width
	}

	pub fn height(&self) -> usize {
		self.height
	}

	pub fn write_pixel(&mut self, x: usize, y: usize, color: u32) {
		if x < self.width && y < self.height {
			self.pixels[y * self.width + x] = color;
		}
	}

	pub fn fill(&mut self, color: u32) {
		self.pixels.fill(color);
	}

	pub fn get_pixel(&self, x: usize, y: usize) -> Option<&u32>{
		if x < self.width && y < self.height {
			Some(&self.pixels[y * self.width + x])
		} else {
			None
		}
	}

	pub fn get_pixel_mut(&mut self, x: usize, y: usize) -> Option<&mut u32>{
		if x < self.width && y < self.height {
			Some(&mut self.pixels[y * self.width + x])
		} else {
			None
		}
	}

	pub fn get_pixels(&self) -> &[u32] {
		&self.pixels
	}
}
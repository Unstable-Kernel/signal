/// 2D signal grid with multiple layers, diffusion, and evaporation.
pub struct SignalGrid {
    pub width: usize,
    pub height: usize,
    cell_size: f32,
    pub layers: Vec<SignalLayer>,
}

pub struct SignalLayer {
    pub name: String,
    pub data: Vec<f32>,
    pub diffusion_rate: f32,
    pub evaporation_rate: f32,
    scratch: Vec<f32>,
}

impl SignalGrid {
    pub fn new(world_width: f32, world_height: f32, cell_size: f32) -> Self {
        let width = (world_width / cell_size).ceil() as usize;
        let height = (world_height / cell_size).ceil() as usize;
        Self { width, height, cell_size, layers: Vec::new() }
    }

    pub fn add_layer(&mut self, name: &str, diffusion_rate: f32, evaporation_rate: f32) {
        let size = self.width * self.height;
        self.layers.push(SignalLayer {
            name: name.to_string(),
            data: vec![0.0; size],
            diffusion_rate,
            evaporation_rate,
            scratch: vec![0.0; size],
        });
    }

    pub fn deposit(&mut self, layer_idx: usize, world_x: f32, world_y: f32, amount: f32) {
        let col = (world_x / self.cell_size) as usize;
        let row = (world_y / self.cell_size) as usize;
        if col < self.width && row < self.height {
            self.layers[layer_idx].data[row * self.width + col] += amount;
        }
    }

    pub fn sample(&self, layer_idx: usize, world_x: f32, world_y: f32) -> f32 {
        let col = (world_x / self.cell_size) as usize;
        let row = (world_y / self.cell_size) as usize;
        if col < self.width && row < self.height {
            self.layers[layer_idx].data[row * self.width + col]
        } else {
            0.0
        }
    }

    pub fn step(&mut self) {
        for layer in self.layers.iter_mut() {
            diffuse(layer, self.width, self.height);
            evaporate(layer);
        }
    }

    pub fn layer_data(&self, layer_idx: usize) -> &[f32] {
        &self.layers[layer_idx].data
    }
}

fn diffuse(layer: &mut SignalLayer, width: usize, height: usize) {
    let rate = layer.diffusion_rate;
    let keep = 1.0 - rate;
    layer.scratch.copy_from_slice(&layer.data);

    for row in 0..height {
        for col in 0..width {
            let idx = row * width + col;
            let mut sum = 0.0f32;
            let mut count = 0u32;
            for dr in -1i32..=1 {
                for dc in -1i32..=1 {
                    if dr == 0 && dc == 0 { continue; }
                    let nr = row as i32 + dr;
                    let nc = col as i32 + dc;
                    if nr >= 0 && nr < height as i32 && nc >= 0 && nc < width as i32 {
                        sum += layer.scratch[nr as usize * width + nc as usize];
                        count += 1;
                    }
                }
            }
            let avg = if count > 0 { sum / count as f32 } else { 0.0 };
            layer.data[idx] = layer.scratch[idx] * keep + avg * rate;
        }
    }
}

fn evaporate(layer: &mut SignalLayer) {
    let factor = 1.0 - layer.evaporation_rate;
    for val in layer.data.iter_mut() {
        *val *= factor;
        if *val < 0.001 { *val = 0.0; }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deposit_and_sample() {
        let mut grid = SignalGrid::new(100.0, 100.0, 10.0);
        grid.add_layer("test", 0.1, 0.02);
        grid.deposit(0, 55.0, 55.0, 1.0);
        assert!(grid.sample(0, 55.0, 55.0) > 0.0);
    }

    #[test]
    fn evaporation_decays() {
        let mut grid = SignalGrid::new(100.0, 100.0, 10.0);
        grid.add_layer("test", 0.0, 0.5);
        grid.deposit(0, 50.0, 50.0, 1.0);
        grid.step();
        assert!(grid.sample(0, 50.0, 50.0) < 0.6);
    }
}

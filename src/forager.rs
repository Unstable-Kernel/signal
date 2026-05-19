use crate::grid::SignalGrid;

/// Physarum-inspired 3-sensor chemotaxis steering.
pub struct ForagerParams {
    pub sensor_offset: f32,
    pub sensor_angle: f32,
    pub turn_speed: f32,
    pub deposit_strength: f32,
    pub signal_layer: usize,
}

impl Default for ForagerParams {
    fn default() -> Self {
        Self {
            sensor_offset: 20.0,
            sensor_angle: 0.5,
            turn_speed: 0.1,
            deposit_strength: 0.5,
            signal_layer: 0,
        }
    }
}

/// Compute steering force for a forager agent.
pub fn forager_steer(
    pos_x: f32, pos_y: f32,
    vel_x: f32, vel_y: f32,
    grid: &SignalGrid,
    params: &ForagerParams,
) -> (f32, f32) {
    let heading = vel_y.atan2(vel_x);
    let speed = (vel_x * vel_x + vel_y * vel_y).sqrt().max(0.01);

    let left = sample_at(pos_x, pos_y, heading + params.sensor_angle, params.sensor_offset, grid, params.signal_layer);
    let center = sample_at(pos_x, pos_y, heading, params.sensor_offset, grid, params.signal_layer);
    let right = sample_at(pos_x, pos_y, heading - params.sensor_angle, params.sensor_offset, grid, params.signal_layer);

    let turn = if center >= left && center >= right {
        0.0
    } else if left > right {
        params.turn_speed
    } else if right > left {
        -params.turn_speed
    } else {
        0.0
    };

    let new_heading = heading + turn;
    (new_heading.cos() * speed - vel_x, new_heading.sin() * speed - vel_y)
}

fn sample_at(px: f32, py: f32, angle: f32, offset: f32, grid: &SignalGrid, layer: usize) -> f32 {
    grid.sample(layer, px + angle.cos() * offset, py + angle.sin() * offset)
}

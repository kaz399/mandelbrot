// Copyright 2026 Yabe Kazuhiro

use log::info;
use qd::Quad;

pub struct MandelbrotState {
    center_x: Quad,
    center_y: Quad,
    scale: Quad,
    info: bool,
    width: u32,
    height: u32,
    max_round: usize,
    min_scale: Quad,
    max_scale: Quad,
}

impl MandelbrotState {
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            center_x: Quad::from(-0.7),
            center_y: Quad::ZERO,
            scale: Quad::from(0.005),
            info: true,
            width,
            height,
            max_round: 512,
            min_scale: Quad::from(1e-30),
            max_scale: Quad::from(0.1),
        }
    }

    pub fn reset(&mut self) {
        self.center_x = Quad::from(-0.7);
        self.center_y = Quad::ZERO;
        self.scale = Quad::from(0.005);
        self.info = true;
    }

    pub fn move_center(&mut self, x: f64, y: f64) {
        self.center_x += Quad::from(x) * self.scale;
        self.center_y += Quad::from(y) * self.scale;
        info!(
            "center ({:.10E}, {:.10E})",
            self.center_x.0, self.center_y.0
        );
    }

    pub fn set_center(&mut self, x: f64, y: f64) {
        self.center_x += Quad::from(x - (self.width as f64 / 2.0)) * self.scale;
        self.center_y += Quad::from((self.height as f64 / 2.0) - y) * self.scale;
        info!(
            "center ({:.10E}, {:.10E})",
            self.center_x.0, self.center_y.0
        );
    }

    pub fn zoom(&mut self, in_out: f64) -> bool {
        self.scale *= Quad::from(1.07_f64.powf(-in_out));

        // Dynamically scale max_round up to 16384 based on logarithmic zoom depth
        let depth = self.scale.0.recip().ln();
        let calculated_round = if depth > 5.3 {
            512 + ((depth - 5.3) * 400.0) as usize
        } else {
            512
        };
        self.max_round = calculated_round.min(16384);

        info!("scale {:.10E}, max_round {}", self.scale.0, self.max_round);

        if self.scale > self.max_scale {
            self.scale = self.max_scale;
            return false;
        }
        if self.scale < self.min_scale {
            info!(
                "scale is smaller than double-double epsilon: {:.10E}",
                self.scale.0
            );
            self.scale = self.min_scale;
            return false;
        }
        true
    }

    /// Zoom while keeping the screen point `(pixel_x, pixel_y)` at the same
    /// world coordinate. `in_out > 0` zooms in, `in_out < 0` zooms out.
    pub fn zoom_at_pixel(&mut self, in_out: f64, pixel_x: f64, pixel_y: f64) -> bool {
        let old_scale = self.scale;
        let result = self.zoom(in_out);
        // wx = center_x + (pixel_x - width/2) * old_scale
        //    = center_x' + (pixel_x - width/2) * self.scale
        // => center_x' = center_x + (pixel_x - width/2) * (old_scale - self.scale)
        let scale_diff = old_scale - self.scale;
        self.center_x += Quad::from(pixel_x - self.width as f64 / 2.0) * scale_diff;
        self.center_y += Quad::from(self.height as f64 / 2.0 - pixel_y) * scale_diff;
        result
    }

    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }

    pub fn max_round(&self) -> usize {
        self.max_round
    }

    pub fn center_x(&self) -> Quad {
        self.center_x
    }

    pub fn center_y(&self) -> Quad {
        self.center_y
    }

    pub fn scale(&self) -> Quad {
        self.scale
    }

    pub fn info_enabled(&self) -> bool {
        self.info
    }

    pub fn toggle_info(&mut self) {
        self.info = !self.info;
    }
}

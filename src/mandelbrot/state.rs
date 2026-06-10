// Copyright 2026 Yabe Kazuhiro

use log::info;

pub struct MandelbrotState {
    center_x: f64,
    center_y: f64,
    scale: f64,
    info: bool,
    width: u32,
    height: u32,
    max_round: usize,
    min_scale: f64,
    max_scale: f64,
}

impl MandelbrotState {
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            center_x: -0.7,
            center_y: 0.0,
            scale: 0.005,
            info: true,
            width,
            height,
            max_round: 512,
            min_scale: f64::EPSILON,
            max_scale: 0.1,
        }
    }

    pub fn reset(&mut self) {
        self.center_x = -0.7;
        self.center_y = 0.0;
        self.scale = 0.005;
        self.info = true;
    }

    pub fn move_center(&mut self, x: f64, y: f64) {
        self.center_x += x * self.scale;
        self.center_y += y * self.scale;
        info!("center ({}, {})", self.center_x, self.center_y);
    }

    pub fn set_center(&mut self, x: f64, y: f64) {
        self.center_x += (x - (self.width as f64 / 2.0)) * self.scale;
        self.center_y += ((self.height as f64 / 2.0) - y) * self.scale;
        info!("center ({}, {})", self.center_x, self.center_y);
    }

    pub fn zoom(&mut self, in_out: f64) -> bool {
        self.scale *= 1.07_f64.powf(-in_out);
        self.max_round = if self.scale > 0.000005 { 512 } else { 1024 };
        info!("scale {}, max_round {}", self.scale, self.max_round);

        if self.scale > self.max_scale {
            self.scale = self.max_scale;
            return false;
        }
        if self.scale < self.min_scale {
            info!("scale is smaller than machine epsilon: {}", self.scale);
            self.scale = self.min_scale;
            return false;
        }
        true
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

    pub fn center_x(&self) -> f64 {
        self.center_x
    }

    pub fn center_y(&self) -> f64 {
        self.center_y
    }

    pub fn scale(&self) -> f64 {
        self.scale
    }

    pub fn info_enabled(&self) -> bool {
        self.info
    }

    pub fn toggle_info(&mut self) {
        self.info = !self.info;
    }
}

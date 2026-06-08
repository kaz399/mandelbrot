// Copyright 2026 Yabe Kazuhiro

use font8x8::{UnicodeFonts, BASIC_FONTS};
use log::info;
use rayon::prelude::*;
use std::time::{Duration, Instant};

pub struct Mandelbrot {
    pub center_x: f64,
    pub center_y: f64,
    pub scale: f64,
    pub info: bool,
    pub rendering_time: Duration,
    drawn: bool,
    max_round: usize,
    min_scale: f64,
    max_scale: f64,
    window_width: u32,
    window_height: u32,
}

impl Mandelbrot {
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            center_x: -0.7,
            center_y: 0.0,
            scale: 0.005,
            info: true,
            rendering_time: Duration::ZERO,
            drawn: false,
            max_round: 512,
            min_scale: f64::EPSILON,
            max_scale: 0.1,
            window_width: width,
            window_height: height,
        }
    }

    pub fn request_redraw(&mut self) {
        self.drawn = false;
    }

    pub fn move_center(&mut self, x: f64, y: f64) {
        self.center_x += x * self.scale;
        self.center_y += y * self.scale;
        info!("center ({}, {})", self.center_x, self.center_y);
    }

    pub fn set_center(&mut self, x: f64, y: f64) {
        self.center_x += (x - (self.window_width as f64 / 2.0)) * self.scale;
        self.center_y += ((self.window_height as f64 / 2.0) - y) * self.scale;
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

    pub fn reset(&mut self) {
        self.drawn = false;
        self.center_x = -0.7;
        self.center_y = 0.0;
        self.scale = 0.005;
        self.max_round = 512;
        self.info = true;
        self.rendering_time = Duration::ZERO;
        self.min_scale = f64::EPSILON;
        self.max_scale = 0.1;
    }

    fn check_divergence(&self, pos_x: f64, pos_y: f64, max_round: usize) -> Option<usize> {
        if pos_x >= 2.0 || pos_y >= 2.0 {
            return Some(1);
        };

        // Main cardioid check
        let x_minus_quarter = pos_x - 0.25;
        let y2 = pos_y * pos_y;
        let q = x_minus_quarter * x_minus_quarter + y2;
        if q * (q + x_minus_quarter) < 0.25 * y2 {
            return None;
        }

        // Period-2 bulb check
        let x_plus_one = pos_x + 1.0;
        if x_plus_one * x_plus_one + y2 < 0.0625 {
            return None;
        }

        let mut xn: f64 = 0.0;
        let mut yn: f64 = 0.0;
        let mut xn_1_power: f64 = 0.0;
        let mut yn_1_power: f64 = 0.0;

        let mut round: usize = 1;
        while round < max_round {
            let xn_1 = xn;
            let yn_1 = yn;

            xn = xn_1_power - yn_1_power + pos_x;
            yn = 2.0 * xn_1 * yn_1 + pos_y;

            // faster than xn.powf(2.0) or nx.powi(2)
            xn_1_power = xn * xn;
            yn_1_power = yn * yn;

            if (xn_1_power + yn_1_power) >= 4.0 {
                return Some(round);
            }
            round += 1
        }
        None
    }

    pub fn text(&mut self, frame: &mut [u8], x: usize, y: usize, text_string: &str) {
        if y >= self.window_height as usize || x >= self.window_width as usize {
            return;
        }
        for (i, chr) in text_string.chars().enumerate() {
            let mut frame_index = 4 * (x + (i * 9) + (y * self.window_width as usize));
            if chr != ' ' {
                if let Some(glyph) = BASIC_FONTS.get(chr) {
                    for bitmap in &glyph {
                        for bit in 0..8 {
                            match *bitmap & 1 << bit {
                                0 => (),
                                _ => {
                                    let font_white: [u8; 12] = [
                                        0xb0, 0xb0, 0xb0, 0xff, // white
                                        0x00, 0x00, 0x00, 0xff, // black
                                        0x00, 0x00, 0x00, 0xff, // black
                                    ];

                                    let pos = frame_index + (4 * bit);
                                    let pixel = &mut frame[pos..(pos + 12)];
                                    pixel.copy_from_slice(&font_white);

                                    let font_black: [u8; 12] = [
                                        0x00, 0x00, 0x00, 0xff, // black
                                        0x00, 0x00, 0x00, 0xff, // black
                                        0x00, 0x00, 0x00, 0xff, // black
                                    ];

                                    let pos =
                                        frame_index + (4 * (bit + self.window_width as usize));
                                    let pixel = &mut frame[pos..(pos + 12)];
                                    pixel.copy_from_slice(&font_black);

                                    let pos = frame_index
                                        + (4 * (bit + (2 * self.window_width) as usize));
                                    let pixel = &mut frame[pos..(pos + 12)];
                                    pixel.copy_from_slice(&font_black);
                                }
                            }
                        }
                        frame_index += 4 * self.window_width as usize;
                    }
                }
            }
        }
    }

    fn round_to_color(&self, round: usize) -> [u8; 4] {
        let section_size = 256_usize;
        let color_table: [(usize, usize, usize); 5] = [
            (0x00, 0x00, 0x80),
            (0x00, 0xff, 0x00),
            (0xff, 0xff, 0x00),
            (0x00, 0xff, 0xff),
            (0x00, 0x00, 0xff),
        ];

        let table_number = round / section_size;
        assert!(table_number + 1 < color_table.len());
        let color_index = round % section_size;

        let (r0, g0, b0) = color_table[table_number];
        let (r1, g1, b1) = color_table[table_number + 1];
        let interporation = |a, b| {
            (((a * (section_size - color_index) + b * color_index) / section_size) & 0xff) as u8
        };

        let r = interporation(r0, r1);
        let g = interporation(g0, g1);
        let b = interporation(b0, b1);

        [r, g, b, 0xff]
    }

    pub fn draw(&mut self, frame: &mut [u8]) {
        if self.drawn {
            return;
        }

        let start_time = Instant::now();
        let min_x = self.center_x - ((self.scale * self.window_width as f64) / 2.0);
        let max_y = self.center_y + ((self.scale * self.window_height as f64) / 2.0);

        // Calculate the byte size of a single row (width * 4 bytes/pixel)
        let row_size = self.window_width as usize * 4;

        frame
            .par_chunks_exact_mut(row_size)
            .enumerate()
            .for_each(|(y_idx, row)| {
                // Calculate y coordinate once per row
                let y = max_y - (y_idx as f64) * self.scale;

                row.chunks_exact_mut(4)
                    .enumerate()
                    .for_each(|(x_idx, pixel)| {
                        // Calculate x coordinate for each pixel in the row
                        let x = min_x + (x_idx as f64) * self.scale;
                        let rgba = match self.check_divergence(x, y, self.max_round) {
                            Some(round) => self.round_to_color(round),
                            None => [0x00, 0x00, 0x00, 0xff],
                        };

                        pixel.copy_from_slice(&rgba);
                    });
            });
        self.rendering_time = start_time.elapsed();
        let rendering_time_msg = format!(
            "rendering time: {}.{:04}[sec]",
            self.rendering_time.as_secs(),
            self.rendering_time.subsec_millis()
        );
        info!("{}", rendering_time_msg);
        if self.info {
            self.text(frame, 5, 5, format!("x: {}", self.center_x).as_str());
            self.text(frame, 5, 17, format!("y: {}", self.center_y).as_str());
            self.text(frame, 5, 29, format!("scale: {}", self.scale).as_str());
            self.text(frame, 5, 41, rendering_time_msg.as_str());
        }

        self.drawn = true;
    }
}

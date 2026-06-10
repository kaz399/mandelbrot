// Copyright 2026 Yabe Kazuhiro

use crate::mandelbrot::core::escape_time;
use crate::mandelbrot::overlay::draw_text;
use crate::mandelbrot::palette::rgba_for_round;
use crate::mandelbrot::MandelbrotState;
use log::info;
use rayon::prelude::*;
use std::time::{Duration, Instant};

pub struct MandelbrotRenderer {
    pub rendering_time: Duration,
    drawn: bool,
}

impl MandelbrotRenderer {
    pub fn new() -> Self {
        Self {
            rendering_time: Duration::ZERO,
            drawn: false,
        }
    }

    pub fn request_redraw(&mut self) {
        self.drawn = false;
    }

    pub fn draw(&mut self, state: &MandelbrotState, frame: &mut [u8]) {
        if self.drawn {
            return;
        }

        let start_time = Instant::now();
        let min_x = state.center_x() - ((state.scale() * state.width() as f64) / 2.0);
        let max_y = state.center_y() + ((state.scale() * state.height() as f64) / 2.0);

        // Calculate the byte size of a single row (width * 4 bytes/pixel)
        let row_size = state.width() as usize * 4;

        frame
            .par_chunks_exact_mut(row_size)
            .enumerate()
            .for_each(|(y_idx, row)| {
                // Calculate y coordinate once per row
                let y = max_y - (y_idx as f64) * state.scale();

                row.chunks_exact_mut(4)
                    .enumerate()
                    .for_each(|(x_idx, pixel)| {
                        // Calculate x coordinate for each pixel in the row
                        let x = min_x + (x_idx as f64) * state.scale();
                        let rgba = match escape_time(x, y, state.max_round()) {
                            Some(round) => rgba_for_round(round),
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
        if state.info_enabled() {
            draw_text(
                frame,
                state.width(),
                state.height(),
                5,
                5,
                format!("x: {}", state.center_x()).as_str(),
            );
            draw_text(
                frame,
                state.width(),
                state.height(),
                5,
                17,
                format!("y: {}", state.center_y()).as_str(),
            );
            draw_text(
                frame,
                state.width(),
                state.height(),
                5,
                29,
                format!("scale: {}", state.scale()).as_str(),
            );
            draw_text(
                frame,
                state.width(),
                state.height(),
                5,
                41,
                rendering_time_msg.as_str(),
            );
        }

        self.drawn = true;
    }
}

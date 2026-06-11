// Copyright 2026 Yabe Kazuhiro

use crate::mandelbrot::core::escape_time;
use crate::mandelbrot::overlay::draw_text;
use crate::mandelbrot::palette::rgba_for_round;
use crate::mandelbrot::MandelbrotState;
use log::info;
use qd::Quad;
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
        let min_x = state.center_x()
            - ((state.scale() * Quad::from(state.width() as f64)) / Quad::from(2.0));
        let max_y = state.center_y()
            + ((state.scale() * Quad::from(state.height() as f64)) / Quad::from(2.0));

        // Calculate the byte size of a single row (width * 4 bytes/pixel)
        let row_size = state.width() as usize * 4;

        frame
            .par_chunks_exact_mut(row_size)
            .enumerate()
            .for_each(|(y_idx, row)| {
                // Calculate y coordinate once per row
                let y = max_y - Quad::from(y_idx as f64) * state.scale();

                row.chunks_exact_mut(4)
                    .enumerate()
                    .for_each(|(x_idx, pixel)| {
                        // Calculate x coordinate for each pixel in the row
                        let x = min_x + Quad::from(x_idx as f64) * state.scale();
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
                format!("x: {:.10E}", state.center_x().0).as_str(),
            );
            draw_text(
                frame,
                state.width(),
                state.height(),
                5,
                17,
                format!("y: {:.10E}", state.center_y().0).as_str(),
            );
            draw_text(
                frame,
                state.width(),
                state.height(),
                5,
                29,
                format!("scale: {:.10E}", state.scale().0).as_str(),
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

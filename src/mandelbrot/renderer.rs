// Copyright 2026 Yabe Kazuhiro

use crate::mandelbrot::core::{
    escape_time_f64, escape_time_perturbed, reference_orbit, F64_PRECISION_LIMIT,
};
use crate::mandelbrot::overlay::draw_text;
use crate::mandelbrot::palette::rgba_for_round;
use crate::mandelbrot::MandelbrotState;
use log::info;
use qd::Quad;
use rayon::prelude::*;
use std::time::{Duration, Instant};

/// Sentinel for a cell that has to be (re)computed.
const UNCOMPUTED: u32 = u32::MAX;
/// Sentinel for a point that belongs to the Mandelbrot set.
const IN_SET: u32 = u32::MAX - 1;

/// Number of rows in one band; bands are computed in parallel.
const BAND_ROWS: usize = 16;
/// Rects with an edge shorter than this are computed pixel by pixel.
const MIN_RECT: usize = 5;

/// Mariani-Silver solver for one horizontal band of the frame.
struct BandSolver<'a, F> {
    /// Escape rounds of this band; `UNCOMPUTED` cells are not computed yet
    band: &'a mut [u32],
    width: usize,
    /// Frame row index of the first band row
    y_offset: usize,
    /// Escape computation for the frame cell (x, y)
    f: &'a F,
}

impl<F> BandSolver<'_, F>
where
    F: Fn(usize, usize) -> u32,
{
    /// Return the cached escape value of cell (x, y), computing it when
    /// needed. `y` is band-local.
    fn cell_value(&mut self, x: usize, y: usize) -> u32 {
        let idx = y * self.width + x;
        if self.band[idx] == UNCOMPUTED {
            self.band[idx] = (self.f)(x, self.y_offset + y);
        }
        self.band[idx]
    }

    /// Mariani-Silver subdivision over one rect (inclusive bounds).
    /// Computes the rect border first; if every border cell has the same
    /// escape value the interior must have it too (escape regions contain no
    /// islands), so it is filled without computing. Otherwise the rect is
    /// split along its longer edge and both halves are solved recursively.
    fn solve_rect(&mut self, x0: usize, y0: usize, x1: usize, y1: usize) {
        if x1 - x0 < MIN_RECT || y1 - y0 < MIN_RECT {
            for y in y0..=y1 {
                for x in x0..=x1 {
                    self.cell_value(x, y);
                }
            }
            return;
        }

        let first = self.cell_value(x0, y0);
        let mut uniform = true;
        for x in x0..=x1 {
            uniform &= self.cell_value(x, y0) == first;
            uniform &= self.cell_value(x, y1) == first;
        }
        for y in y0 + 1..y1 {
            uniform &= self.cell_value(x0, y) == first;
            uniform &= self.cell_value(x1, y) == first;
        }

        if uniform {
            for y in y0 + 1..y1 {
                self.band[y * self.width + x0 + 1..y * self.width + x1].fill(first);
            }
            return;
        }

        if x1 - x0 >= y1 - y0 {
            let x_mid = (x0 + x1) / 2;
            self.solve_rect(x0, y0, x_mid, y1);
            self.solve_rect(x_mid, y0, x1, y1);
        } else {
            let y_mid = (y0 + y1) / 2;
            self.solve_rect(x0, y0, x1, y_mid);
            self.solve_rect(x0, y_mid, x1, y1);
        }
    }
}

/// Solve every band of the frame in parallel with [`BandSolver`].
fn compute_bands<F>(rounds: &mut [u32], width: usize, f: &F)
where
    F: Fn(usize, usize) -> u32 + Sync,
{
    rounds
        .par_chunks_mut(width * BAND_ROWS)
        .enumerate()
        .for_each(|(band_idx, band)| {
            let band_height = band.len() / width;
            let mut solver = BandSolver {
                band,
                width,
                y_offset: band_idx * BAND_ROWS,
                f,
            };
            solver.solve_rect(0, 0, width - 1, band_height - 1);
        });
}

pub struct MandelbrotRenderer {
    pub rendering_time: Duration,
    drawn: bool,
    computed: bool,
    // Cached escape rounds for every pixel of the previous frame
    rounds: Vec<u32>,
    prev_center_x: Quad,
    prev_center_y: Quad,
    prev_scale: Quad,
    prev_max_round: usize,
}

impl MandelbrotRenderer {
    pub fn new() -> Self {
        Self {
            rendering_time: Duration::ZERO,
            drawn: false,
            computed: false,
            rounds: Vec::new(),
            prev_center_x: Quad::ZERO,
            prev_center_y: Quad::ZERO,
            prev_scale: Quad::ZERO,
            prev_max_round: 0,
        }
    }

    /// Redraw the frame from the cached escape rounds (overlay or palette
    /// changes only).
    pub fn request_redraw(&mut self) {
        self.drawn = false;
    }

    /// Recompute escape rounds (view parameters changed).
    pub fn request_recompute(&mut self) {
        self.drawn = false;
        self.computed = false;
    }

    pub fn draw(&mut self, state: &MandelbrotState, frame: &mut [u8]) {
        if self.drawn {
            return;
        }

        let start_time = Instant::now();
        if !self.computed {
            self.compute(state);
            self.computed = true;
        }

        let width = state.width() as usize;
        // Calculate the byte size of a single row (width * 4 bytes/pixel)
        let row_size = width * 4;
        frame
            .par_chunks_exact_mut(row_size)
            .zip(self.rounds.par_chunks_exact(width))
            .for_each(|(frame_row, round_row)| {
                for (pixel, &round) in frame_row.chunks_exact_mut(4).zip(round_row) {
                    let rgba = if round == IN_SET {
                        [0x00, 0x00, 0x00, 0xff]
                    } else {
                        rgba_for_round(round as usize)
                    };
                    pixel.copy_from_slice(&rgba);
                }
            });

        self.rendering_time = start_time.elapsed();
        let rendering_time_msg = format!(
            "rendering time: {}.{:03}[sec]",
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

    /// Fill `self.rounds` with escape rounds for the current view. When only
    /// the center moved by a whole number of pixels (pan), already computed
    /// cells are shifted and reused, and only the exposed area is computed.
    fn compute(&mut self, state: &MandelbrotState) {
        let width = state.width() as usize;
        let height = state.height() as usize;

        if self.rounds.len() != width * height {
            self.rounds = vec![UNCOMPUTED; width * height];
        } else if self.prev_scale == state.scale() && self.prev_max_round == state.max_round() {
            self.shift_cache(state, width, height);
        } else {
            self.rounds.fill(UNCOMPUTED);
        }

        let min_x = state.center_x()
            - ((state.scale() * Quad::from(state.width() as f64)) / Quad::from(2.0));
        let max_y = state.center_y()
            + ((state.scale() * Quad::from(state.height() as f64)) / Quad::from(2.0));

        // Use the f64 fast path while a pixel is still much larger than the
        // f64 rounding error; switch to double-double only for deep zooms.
        let use_f64 = state.scale().0 > F64_PRECISION_LIMIT;
        let scale_f64 = state.scale().0;
        let min_x_f64 = min_x.0;
        let max_y_f64 = max_y.0;
        let max_round = state.max_round();

        if use_f64 {
            let f = |x_idx: usize, y_idx: usize| -> u32 {
                let x = min_x_f64 + x_idx as f64 * scale_f64;
                let y = max_y_f64 - y_idx as f64 * scale_f64;
                match escape_time_f64(x, y, max_round) {
                    Some(round) => round as u32,
                    None => IN_SET,
                }
            };
            compute_bands(&mut self.rounds, width, &f);
        } else {
            // Perturbation: compute one double-double reference orbit at the
            // view center per frame; every pixel then iterates only its f64
            // delta from that orbit.
            let orbit = reference_orbit(state.center_x(), state.center_y(), max_round);
            let half_width = state.width() as f64 / 2.0;
            let half_height = state.height() as f64 / 2.0;
            let f = |x_idx: usize, y_idx: usize| -> u32 {
                let dcx = (x_idx as f64 - half_width) * scale_f64;
                let dcy = (half_height - y_idx as f64) * scale_f64;
                match escape_time_perturbed(dcx, dcy, &orbit, max_round) {
                    Some(round) => round as u32,
                    None => IN_SET,
                }
            };
            compute_bands(&mut self.rounds, width, &f);
        }

        self.prev_center_x = state.center_x();
        self.prev_center_y = state.center_y();
        self.prev_scale = state.scale();
        self.prev_max_round = state.max_round();
    }

    /// Shift the cached rounds so that cells still visible after a pan keep
    /// their values. Cells exposed by the pan are marked `UNCOMPUTED`. Falls
    /// back to a full invalidation when the pan is not a whole number of
    /// pixels.
    fn shift_cache(&mut self, state: &MandelbrotState, width: usize, height: usize) {
        let dx = ((state.center_x() - self.prev_center_x) / state.scale()).0;
        let dy = ((state.center_y() - self.prev_center_y) / state.scale()).0;
        let pan_x = dx.round();
        let pan_y = dy.round();
        if (dx - pan_x).abs() > 0.01 || (dy - pan_y).abs() > 0.01 {
            self.rounds.fill(UNCOMPUTED);
            return;
        }
        let pan_x = pan_x as isize;
        let pan_y = pan_y as isize;
        if pan_x == 0 && pan_y == 0 {
            return;
        }

        let mut shifted = vec![UNCOMPUTED; width * height];
        for y_idx in 0..height {
            // The screen y axis points down while the complex y axis points up
            let src_y = y_idx as isize - pan_y;
            if src_y < 0 || src_y >= height as isize {
                continue;
            }
            let x_start = 0.max(-pan_x) as usize;
            let x_end = ((width as isize).min(width as isize - pan_x)).max(0) as usize;
            if x_start >= x_end {
                continue;
            }
            // x_start + pan_x is always within [0, width) here
            let src_start = src_y as usize * width + (x_start as isize + pan_x) as usize;
            let src_end = src_start + (x_end - x_start);
            shifted[y_idx * width + x_start..y_idx * width + x_end]
                .copy_from_slice(&self.rounds[src_start..src_end]);
        }
        self.rounds = shifted;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn border_tracing_matches_brute_force() {
        let (width, height) = (64usize, 48usize);
        let state = MandelbrotState::new(width as u32, height as u32);
        let mut renderer = MandelbrotRenderer::new();
        renderer.compute(&state);

        let min_x = state.center_x()
            - ((state.scale() * Quad::from(width as f64)) / Quad::from(2.0));
        let max_y = state.center_y()
            + ((state.scale() * Quad::from(height as f64)) / Quad::from(2.0));
        let mut mismatch = 0;
        for y_idx in 0..height {
            for x_idx in 0..width {
                let x = min_x.0 + x_idx as f64 * state.scale().0;
                let y = max_y.0 - y_idx as f64 * state.scale().0;
                let expected = match escape_time_f64(x, y, state.max_round()) {
                    Some(round) => round as u32,
                    None => IN_SET,
                };
                if renderer.rounds[y_idx * width + x_idx] != expected {
                    mismatch += 1;
                }
            }
        }
        // Uniform-border fills may rarely miss a sub-pixel feature; allow a
        // tiny tolerance but require a virtually identical image.
        assert!(
            mismatch * 200 < width * height,
            "too many mismatches: {}/{}",
            mismatch,
            width * height
        );
    }

    #[test]
    fn pan_shift_matches_full_recompute() {
        let mut state = MandelbrotState::new(64, 48);
        let mut renderer = MandelbrotRenderer::new();
        renderer.compute(&state);

        // Pan by a whole number of pixels in both directions
        state.move_center(7.0, -3.0);
        renderer.compute(&state);

        let mut fresh = MandelbrotRenderer::new();
        fresh.compute(&state);
        assert_eq!(renderer.rounds, fresh.rounds);
    }
}

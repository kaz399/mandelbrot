// Copyright 2026 Yabe Kazuhiro

use qd::Quad;

/// Largest pixel scale at which plain f64 arithmetic is still accurate enough.
///
/// Coordinates satisfy |c| <= 2, so the f64 ulp is about 4.4e-16. At a pixel
/// scale of 1e-13 the rounding error is below 1% of a pixel, which is
/// visually indistinguishable from the double-double result.
pub const F64_PRECISION_LIMIT: f64 = 1e-13;

/// f64 fast path of [`escape_time`]. Used while the zoom is shallow enough
/// that double-double precision is unnecessary.
pub fn escape_time_f64(cx: f64, cy: f64, max_round: usize) -> Option<usize> {
    if cx.abs() >= 2.0 || cy.abs() >= 2.0 {
        return Some(1);
    }

    // Main cardioid check
    let x_minus_quarter = cx - 0.25;
    let y2 = cy * cy;
    let q = x_minus_quarter * x_minus_quarter + y2;
    if q * (q + x_minus_quarter) < 0.25 * y2 {
        return None;
    }

    // Period-2 bulb check
    let x_plus_one = cx + 1.0;
    if x_plus_one * x_plus_one + y2 < 0.0625 {
        return None;
    }

    let mut xn: f64 = 0.0;
    let mut yn: f64 = 0.0;
    let mut xn_1_power: f64 = 0.0;
    let mut yn_1_power: f64 = 0.0;

    // Periodicity check (Brent): an orbit that revisits a saved point exactly
    // is cycling and will never escape. Escaping orbits never repeat, so
    // exact equality cannot cause a false positive.
    let mut saved_x: f64 = 0.0;
    let mut saved_y: f64 = 0.0;
    let mut next_save: usize = 8;

    let mut round: usize = 1;
    while round < max_round {
        let xn_1 = xn;
        let yn_1 = yn;

        xn = xn_1_power - yn_1_power + cx;
        yn = 2.0 * xn_1 * yn_1 + cy;

        xn_1_power = xn * xn;
        yn_1_power = yn * yn;

        if (xn_1_power + yn_1_power) >= 4.0 {
            return Some(round);
        }

        if xn == saved_x && yn == saved_y {
            return None;
        }
        if round == next_save {
            saved_x = xn;
            saved_y = yn;
            next_save *= 2;
        }
        round += 1
    }
    None
}

pub fn escape_time(cx: Quad, cy: Quad, max_round: usize) -> Option<usize> {
    let two = Quad::from(2.0);
    if cx.abs() >= two || cy.abs() >= two {
        return Some(1);
    }

    // Main cardioid check
    let quarter = Quad::from(0.25);
    let x_minus_quarter = cx - quarter;
    let y2 = cy * cy;
    let q = x_minus_quarter * x_minus_quarter + y2;
    if q * (q + x_minus_quarter) < quarter * y2 {
        return None;
    }

    // Period-2 bulb check
    let x_plus_one = cx + Quad::from(1.0);
    if x_plus_one * x_plus_one + y2 < Quad::from(0.0625) {
        return None;
    }

    let mut xn = Quad::ZERO;
    let mut yn = Quad::ZERO;
    let mut xn_1_power = Quad::ZERO;
    let mut yn_1_power = Quad::ZERO;

    // Periodicity check (Brent): an orbit that revisits a saved point exactly
    // is cycling and will never escape. Escaping orbits never repeat, so
    // exact equality cannot cause a false positive.
    let mut saved_x = Quad::ZERO;
    let mut saved_y = Quad::ZERO;
    let mut next_save: usize = 8;

    let mut round: usize = 1;
    let four = Quad::from(4.0);
    let two_dd = Quad::from(2.0);
    while round < max_round {
        let xn_1 = xn;
        let yn_1 = yn;

        xn = xn_1_power - yn_1_power + cx;
        yn = two_dd * xn_1 * yn_1 + cy;

        // faster than xn.powf(2.0) or nx.powi(2)
        xn_1_power = xn * xn;
        yn_1_power = yn * yn;

        if (xn_1_power + yn_1_power) >= four {
            return Some(round);
        }

        if xn == saved_x && yn == saved_y {
            return None;
        }
        if round == next_save {
            saved_x = xn;
            saved_y = yn;
            next_save *= 2;
        }
        round += 1
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn f64_path_matches_quad_path() {
        // Sample a grid covering the default view (center -0.7+0i, scale 5e-3)
        let max_round = 512;
        let mut mismatch = 0;
        let mut total = 0;
        for iy in -24..=24 {
            for ix in -32..=32 {
                let cx = -0.7 + (ix as f64) * 0.05;
                let cy = (iy as f64) * 0.05;
                let fast = escape_time_f64(cx, cy, max_round);
                let slow = escape_time(Quad::from(cx), Quad::from(cy), max_round);
                total += 1;
                // Iteration counts may differ by a few near the set boundary
                // due to rounding; identical results are expected elsewhere.
                match (fast, slow) {
                    (Some(a), Some(b)) if a == b => {}
                    (None, None) => {}
                    _ => mismatch += 1,
                }
            }
        }
        assert!(
            mismatch * 100 < total,
            "too many mismatches: {}/{}",
            mismatch,
            total
        );
    }
}

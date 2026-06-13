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

/// Reference orbit for perturbation rendering: the orbit of c = (cx, cy)
/// iterated in double-double and stored as f64 approximations. Entry 0 is
/// z_0 = 0. The orbit ends after `max_round` entries or one entry past the
/// point where it escapes (|z|^2 >= 4).
pub fn reference_orbit(cx: Quad, cy: Quad, max_round: usize) -> Vec<(f64, f64)> {
    let four = Quad::from(4.0);
    let two = Quad::from(2.0);
    let mut orbit = Vec::with_capacity(max_round + 1);
    let mut zx = Quad::ZERO;
    let mut zy = Quad::ZERO;
    let mut zx_power = Quad::ZERO;
    let mut zy_power = Quad::ZERO;
    orbit.push((0.0, 0.0));
    while orbit.len() <= max_round {
        let new_zx = zx_power - zy_power + cx;
        zy = two * zx * zy + cy;
        zx = new_zx;
        orbit.push((zx.0, zy.0));
        zx_power = zx * zx;
        zy_power = zy * zy;
        if (zx_power + zy_power) >= four {
            break;
        }
    }
    orbit
}

/// Perturbation escape time. `(dcx, dcy)` is the offset of the pixel from
/// the reference point whose orbit is `orbit`; everything runs in f64
/// because only the small difference from the reference orbit is iterated:
/// dz_{n+1} = 2 * Z_n * dz_n + dz_n^2 + dc.
///
/// Glitches are avoided by rebasing (Zhuoran's method): whenever the full
/// value Z + dz gets smaller than dz, or the reference orbit runs out, the
/// full value becomes the new dz and the reference index restarts at zero
/// (valid because Z_0 = 0).
pub fn escape_time_perturbed(
    dcx: f64,
    dcy: f64,
    orbit: &[(f64, f64)],
    max_round: usize,
) -> Option<usize> {
    let mut dzx: f64 = 0.0;
    let mut dzy: f64 = 0.0;
    let mut m: usize = 0;
    let (mut ref_x, mut ref_y) = orbit[0];

    // Periodicity check on the iteration state (m, dz). The state fully
    // determines all following iterations, so revisiting a saved state
    // exactly proves the orbit cycles and never escapes.
    let mut saved_dzx: f64 = 0.0;
    let mut saved_dzy: f64 = 0.0;
    let mut saved_m: usize = 0;
    let mut next_save: usize = 8;

    let mut round: usize = 1;
    while round < max_round {
        // dz = (2 * Z[m] + dz) * dz + dc
        let sum_x = 2.0 * ref_x + dzx;
        let sum_y = 2.0 * ref_y + dzy;
        let new_dzx = sum_x * dzx - sum_y * dzy + dcx;
        dzy = sum_x * dzy + sum_y * dzx + dcy;
        dzx = new_dzx;
        m += 1;

        (ref_x, ref_y) = orbit[m];
        let zx = ref_x + dzx;
        let zy = ref_y + dzy;
        let z_power = zx * zx + zy * zy;
        if z_power >= 4.0 {
            return Some(round);
        }

        if z_power < (dzx * dzx + dzy * dzy) || m + 1 >= orbit.len() {
            dzx = zx;
            dzy = zy;
            m = 0;
            (ref_x, ref_y) = (0.0, 0.0);
        }

        if dzx == saved_dzx && dzy == saved_dzy && m == saved_m {
            return None;
        }
        if round == next_save {
            saved_dzx = dzx;
            saved_dzy = dzy;
            saved_m = m;
            next_save *= 2;
        }
        round += 1
    }
    None
}

/// Double-double escape time. No longer called by the renderer (superseded
/// by [`escape_time_perturbed`]); kept as the ground truth for tests.
#[cfg_attr(not(test), allow(dead_code))]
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
    fn perturbed_matches_quad_path() {
        // Deep view (scale 1e-20) near the seahorse valley; the double-double
        // path is the ground truth there.
        let max_round = 2000;
        let cx = Quad::from(-0.743643887037151);
        let cy = Quad::from(0.13182590420533);
        let scale = 1e-20_f64;
        let orbit = reference_orbit(cx, cy, max_round);
        let mut mismatch = 0;
        let mut total = 0;
        for iy in -8..=8 {
            for ix in -8..=8 {
                let dcx = ix as f64 * 40.0 * scale;
                let dcy = iy as f64 * 30.0 * scale;
                let fast = escape_time_perturbed(dcx, dcy, &orbit, max_round);
                let slow = escape_time(cx + Quad::from(dcx), cy + Quad::from(dcy), max_round);
                total += 1;
                match (fast, slow) {
                    (Some(a), Some(b)) if a == b => {}
                    (None, None) => {}
                    _ => mismatch += 1,
                }
            }
        }
        assert!(
            mismatch * 20 < total,
            "too many mismatches: {}/{}",
            mismatch,
            total
        );
    }

    #[test]
    fn perturbed_matches_f64_path() {
        // Scale where the f64 path is still valid: both algorithms must
        // produce the same image (seamless tier handoff).
        let max_round = 512;
        let cx = -0.743643887037151_f64;
        let cy = 0.13182590420533_f64;
        let scale = 1e-10_f64;
        let orbit = reference_orbit(Quad::from(cx), Quad::from(cy), max_round);
        let mut mismatch = 0;
        let mut total = 0;
        for iy in -8..=8 {
            for ix in -8..=8 {
                let dcx = ix as f64 * 40.0 * scale;
                let dcy = iy as f64 * 30.0 * scale;
                let fast = escape_time_perturbed(dcx, dcy, &orbit, max_round);
                let slow = escape_time_f64(cx + dcx, cy + dcy, max_round);
                total += 1;
                match (fast, slow) {
                    (Some(a), Some(b)) if a == b => {}
                    (None, None) => {}
                    _ => mismatch += 1,
                }
            }
        }
        assert!(
            mismatch * 20 < total,
            "too many mismatches: {}/{}",
            mismatch,
            total
        );
    }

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

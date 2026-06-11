// Copyright 2026 Yabe Kazuhiro

use qd::Quad;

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
        round += 1
    }
    None
}

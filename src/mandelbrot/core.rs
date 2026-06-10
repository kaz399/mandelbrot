// Copyright 2026 Yabe Kazuhiro

pub fn escape_time(cx: f64, cy: f64, max_round: usize) -> Option<usize> {
    if cx >= 2.0 || cy >= 2.0 {
        return Some(1);
    };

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

    let mut round: usize = 1;
    while round < max_round {
        let xn_1 = xn;
        let yn_1 = yn;

        xn = xn_1_power - yn_1_power + cx;
        yn = 2.0 * xn_1 * yn_1 + cy;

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

# Rendering Performance Optimization

This document summarizes the performance improvements applied to the
computation and rendering pipeline in June 2026.

## Summary

| # | Improvement | Main benefit |
|---|-------------|--------------|
| 1 | Release build tuning | Faster code everywhere, especially FMA-heavy `qd` arithmetic |
| 2 | Adaptive precision (f64 fast path) | ~5x faster while the zoom is shallow |
| 3 | Periodicity check (Brent) | ~3.5x faster on views containing set interior at high `max_round` |
| 4 | Escape-round cache + pan reuse | Overlay toggle and pan no longer recompute the whole frame |
| 5 | Border tracing (Mariani-Silver) | ~4x faster on interior regions not covered by analytic checks |

Combined effect at the default view (640x480, `max_round` 512): one frame
went from about 74 ms (single-thread equivalent) to under 2 ms wall time
with Rayon parallelism.

## 1. Release build tuning

* `Cargo.toml`: added `[profile.release]` with `lto = "fat"` and
  `codegen-units = 1`.
* `.cargo/config.toml`: added `target-cpu=native`. This enables FMA
  instructions, which the `qd` extended-precision arithmetic relies on
  heavily.

## 2. Adaptive precision switching

Investigation revealed that `qd::Quad` in this crate is a
**double-double** type (105-bit mantissa, ~31 decimal digits), not a
quad-double. All pixels were computed with it regardless of zoom depth,
even though plain `f64` is accurate enough for most of the zoom range.

* `core.rs`: added `escape_time_f64`, an `f64` clone of the
  double-double `escape_time`.
* `renderer.rs`: selects the path per frame based on the pixel scale.
* Threshold: `F64_PRECISION_LIMIT = 1e-13`. Coordinates satisfy
  `|c| <= 2`, so the f64 ulp is about 4.4e-16; at a pixel scale of 1e-13
  the rounding error stays below 1% of a pixel.

Measured ~5x faster than the double-double path at the default view.

## 3. Periodicity check

Both escape functions now run Brent-style cycle detection: the orbit is
compared against a point saved at power-of-two iterations. An orbit that
revisits a saved value exactly is cycling and will never escape, so the
point is classified as inside the set immediately instead of iterating
up to `max_round`. Escaping orbits never repeat, so exact equality
cannot produce a false positive and the output is bit-identical.

Measured ~3.5x faster at `max_round = 16384` on the default view
(interior-heavy).

## 4. Escape-round cache and pan reuse

`MandelbrotRenderer` now keeps the per-pixel escape rounds in a `u32`
buffer separate from the RGBA frame:

* `request_redraw()` re-colorizes from the cache without recomputing
  (used by the info-overlay toggle).
* `request_recompute()` invalidates the cache (used when the view
  changes).
* When only the center moved by a whole number of pixels (mouse drag,
  arrow keys), the cached rounds are shifted and only the exposed
  stripes are computed (`shift_cache`).

## 5. Border tracing (Mariani-Silver)

The frame is split into 16-row bands (`BAND_ROWS`) processed in
parallel. Inside each band, rectangles are subdivided recursively: the
border of a rectangle is computed first, and if every border cell has
the same escape value, the interior is filled without computing it
(escape regions contain no islands). Otherwise the rectangle is split
along its longer edge and both halves are solved recursively
(`BandSolver::solve_rect`).

This mainly helps interior regions where the analytic cardioid/bulb
shortcuts do not apply (e.g. minibrots) and large uniform color bands.

Known trade-off: a uniform-border fill can in principle skip a feature
smaller than one pixel that does not touch the rectangle border. This is
the standard behavior of this technique (also used by Fractint); a test
verifies that the result matches brute force on the default view.

## Benchmark results

640x480, escape computation only (colorize excluded), best of 5,
Apple Silicon, Rayon parallel:

| Scenario | Before #5 | After #5 |
|----------|-----------|----------|
| Default view (`max_round` 512) | 1.34 ms | 1.8 ms |
| Cardioid interior (`max_round` 5382) | 73 us | 101 us |
| Minibrot interior (`max_round` 5382) | 1.43 ms | 0.33 ms |
| Seahorse-valley boundary (`max_round` 5382) | 29.0 ms | 26.7 ms |

The small regression at the default view comes from the coarser parallel
granularity (30 bands instead of 480 rows); at ~2 ms it is not
perceptible.

Single-thread comparison of the escape kernels (default view):

| Kernel | `max_round` 512 | `max_round` 16384 |
|--------|-----------------|-------------------|
| double-double, no periodicity check | 74 ms | (not measured, >600 ms est.) |
| f64, no periodicity check | 14 ms | 175 ms |
| f64 + periodicity check | 14 ms | 49 ms |

## Other fixes

* Rendering-time display printed `subsec_millis()` (0-999) with a
  4-digit pad, showing 1 ms as `0.0001[sec]`. Fixed to 3 digits in both
  the overlay and the <kbd>D</kbd> key output.

## Verification

* `cargo test`: f64/double-double consistency, border tracing vs brute
  force, pan shift vs full recompute.
* `cargo clippy --release`: no warnings.

## Future work

* **Perturbation theory**: compute one reference orbit at high precision
  and per-pixel deltas in f64. This is the main lever for deep zooms
  (`scale < 1e-13`), where the double-double path is still the
  bottleneck, and would also allow zooming beyond the current 1e-30
  limit.
* **SIMD**: vectorize the f64 escape loop (4-8 pixels per lane batch).

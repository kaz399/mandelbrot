<!-- Copyright 2026 GROOVE X, Inc. -->

# リファクタリング案: 描画処理とマンデルブロ集合演算の分離

## 目的

`src/mandelbrot.rs` が現在持っている責務を分離し、以下を明確に分ける。

- マンデルブロ集合の計算
- 画面状態の管理
- フレームバッファへの描画
- 文字オーバーレイ描画

これにより、計算ロジックの単体テスト、描画処理の差し替え、保守性の向上を狙う。

## 提案するファイル分割

```text
src/
  main.rs
  mandelbrot/
    mod.rs
    state.rs
    core.rs
    renderer.rs
    overlay.rs
    palette.rs
```

### `state.rs`

画面状態だけを保持する。

- `center_x`
- `center_y`
- `scale`
- `window_width`
- `window_height`
- `max_round`
- `info`
- `rendering_time`
- `drawn`

責務:

- 中心位置の移動
- ズーム
- リセット
- 画面座標から複素平面座標への変換

### `core.rs`

マンデルブロ集合の計算だけを担当する。

責務:

- `escape_time` の計算
- main cardioid 判定
- period-2 bulb 判定
- 反復計算

この層は `frame` や `font8x8` を知らない。

### `palette.rs`

反復回数から色を決める。

責務:

- 反復回数 -> RGBA 変換
- 色テーブル補間

### `overlay.rs`

文字描画だけを担当する。

責務:

- `font8x8` を使ったテキスト描画
- 情報表示の描画

### `renderer.rs`

実際のフレーム描画を担当する。

責務:

- `state` を参照して画面全体を描画
- `core` を使って各ピクセルの escape time を計算
- `palette` を使って色を決定
- `overlay` を使って情報表示を描画
- `rendering_time` の計測

### `mod.rs`

外部公開の窓口にする。

- 必要な型や関数を再公開する
- `main.rs` からの参照点を単純化する

## API 案

### `state.rs`

```rust
pub struct MandelbrotState {
    pub center_x: f64,
    pub center_y: f64,
    pub scale: f64,
    pub info: bool,
    pub rendering_time: std::time::Duration,
}

impl MandelbrotState {
    pub fn new(width: u32, height: u32) -> Self;
    pub fn reset(&mut self);
    pub fn move_center(&mut self, dx: f64, dy: f64);
    pub fn set_center_from_pixel(&mut self, x: f64, y: f64);
    pub fn zoom(&mut self, factor: f64) -> bool;
}
```

### `core.rs`

```rust
pub fn escape_time(cx: f64, cy: f64, max_round: usize) -> Option<usize>;
```

### `palette.rs`

```rust
pub fn rgba_for_round(round: usize) -> [u8; 4];
```

### `overlay.rs`

```rust
pub fn draw_text(frame: &mut [u8], width: u32, height: u32, x: usize, y: usize, text: &str);
```

### `renderer.rs`

```rust
pub struct MandelbrotRenderer {
    max_round: usize,
}

impl MandelbrotRenderer {
    pub fn new() -> Self;
    pub fn set_max_round(&mut self, max_round: usize);
    pub fn render(&self, state: &mut MandelbrotState, frame: &mut [u8]);
}
```

### `mod.rs`

```rust
pub mod core;
pub mod overlay;
pub mod palette;
pub mod renderer;
pub mod state;

pub use renderer::MandelbrotRenderer;
pub use state::MandelbrotState;
```

## `main.rs` 側の使い方

`main.rs` は入力処理とウィンドウ管理に集中し、描画だけを renderer に委譲する。

```rust
let mut mandelbrot = mandelbrot::MandelbrotState::new(WINDOW_WIDTH, WINDOW_HEIGHT);
let renderer = mandelbrot::MandelbrotRenderer::new();

renderer.render(&mut mandelbrot, pixels.frame_mut());
```

## 段階的な移行順

1. `check_divergence` と `round_to_color` を純関数化して `core.rs` と `palette.rs` に分ける
2. `text()` を `overlay.rs` に移す
3. `draw()` を `renderer.rs` に移す
4. `center_x`、`center_y`、`scale`、`window_width`、`window_height` を `state.rs` に集約する
5. `mod.rs` で再公開して `main.rs` の変更箇所を最小化する

## 期待できる効果

- 計算ロジックだけを単体で扱いやすくなる
- 描画バックエンド変更時の影響を局所化できる
- `main.rs` の見通しがよくなる
- 将来的なベンチマークや最適化を進めやすくなる

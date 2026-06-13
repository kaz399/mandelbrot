// Copyright 2026 Yabe Kazuhiro

use log::{error, info};
use pixels::{Error, Pixels, SurfaceTexture};
use std::sync::Arc;
use std::time::Instant;
use winit::application::ApplicationHandler;
use winit::dpi::{LogicalPosition, LogicalSize, PhysicalPosition};
use winit::event::{DeviceEvent, DeviceId, MouseButton, StartCause, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::KeyCode;
use winit::window::{Window, WindowId};
use winit_input_helper::WinitInputHelper;

mod mandelbrot;

const WINDOW_WIDTH: u32 = 640;
const WINDOW_HEIGHT: u32 = 480;

/// Minimum drag distance (pixels) before a left-button movement is treated
/// as a pan rather than a click.
const DRAG_THRESHOLD: f64 = 5.0;
/// Maximum interval (ms) between clicks to be counted as a double-click.
const DOUBLE_CLICK_MS: u128 = 400;
/// Per-frame zoom step applied during auto-zoom.
const AUTO_ZOOM_STEP: f64 = 0.3;

struct App {
    input: WinitInputHelper,
    window: Option<Arc<Window>>,
    pixels: Option<Pixels<'static>>,
    mb_state: mandelbrot::MandelbrotState,
    mb_render: mandelbrot::MandelbrotRenderer,
    // Click / drag tracking
    pressed_pos_x: f64,
    pressed_pos_y: f64,
    pressed_time: Instant,
    is_double_click: bool,
    drag_occurred: bool,
    /// Axis lock for Shift+drag: Some(true) = horizontal, Some(false) = vertical
    drag_axis: Option<bool>,
    drag_last_x: f64,
    drag_last_y: f64,
    // Auto zoom
    auto_zoom_active: bool,
}

impl App {
    fn new() -> Self {
        Self {
            input: WinitInputHelper::new(),
            window: None,
            pixels: None,
            mb_state: mandelbrot::MandelbrotState::new(WINDOW_WIDTH, WINDOW_HEIGHT),
            mb_render: mandelbrot::MandelbrotRenderer::new(),
            pressed_pos_x: 0.0,
            pressed_pos_y: 0.0,
            pressed_time: Instant::now(),
            is_double_click: false,
            drag_occurred: false,
            drag_axis: None,
            drag_last_x: 0.0,
            drag_last_y: 0.0,
            auto_zoom_active: false,
        }
    }

    fn create_window(event_loop: &ActiveEventLoop) -> Window {
        let size = LogicalSize::new(WINDOW_WIDTH as f64, WINDOW_HEIGHT as f64);
        event_loop
            .create_window(
                Window::default_attributes()
                    .with_title("Mandelbrot")
                    .with_inner_size(size)
                    .with_min_inner_size(size),
            )
            .unwrap()
    }

    fn render(&mut self, event_loop: &ActiveEventLoop) {
        let Some(pixels) = self.pixels.as_mut() else {
            return;
        };

        self.mb_render.draw(&self.mb_state, pixels.frame_mut());
        if pixels
            .render()
            .map_err(|e| error!("pixels.render() failed: {}", e))
            .is_err()
        {
            event_loop.exit();
        }
    }

    fn update(&mut self, event_loop: &ActiveEventLoop) {
        self.input.end_step();

        if self.input.key_pressed(KeyCode::KeyQ)
            || self.input.close_requested()
            || self.input.destroyed()
        {
            event_loop.exit();
            return;
        }

        if let Some(size) = self.input.window_resized() {
            if let Some(pixels) = self.pixels.as_mut() {
                if let Err(e) = pixels.resize_surface(size.width, size.height) {
                    error!("pixels.resize_surface() failed: {}", e);
                    event_loop.exit();
                    return;
                }
            }
        }

        if self.input.key_pressed(KeyCode::Space) {
            self.auto_zoom_active = false;
            self.mb_state.reset();
            self.mb_render.request_recompute();
        }

        self.update_mouse();
        self.update_zoom();
        self.update_keyboard_move();
        self.update_info();

        if let Some(window) = self.window.as_ref() {
            window.request_redraw();
        }
    }

    fn cursor_pixel(&self) -> Option<(usize, usize)> {
        let pixels = self.pixels.as_ref()?;
        let cursor = self.input.cursor()?;
        Some(
            pixels
                .window_pos_to_pixel(cursor)
                .unwrap_or_else(|pos| pixels.clamp_pixel_pos(pos)),
        )
    }

    fn shift_held(&self) -> bool {
        self.input.key_held(KeyCode::ShiftLeft) || self.input.key_held(KeyCode::ShiftRight)
    }

    fn ctrl_held(&self) -> bool {
        self.input.key_held(KeyCode::ControlLeft) || self.input.key_held(KeyCode::ControlRight)
    }

    fn update_mouse(&mut self) {
        let cursor_pixel = self.cursor_pixel();
        let shift = self.shift_held();

        // --- Left button pressed ---
        if self.input.mouse_pressed(MouseButton::Left) {
            if let Some((px, py)) = cursor_pixel {
                let elapsed = self.pressed_time.elapsed().as_millis();
                self.pressed_time = Instant::now();

                if elapsed < DOUBLE_CLICK_MS && !self.drag_occurred {
                    // Double click: zoom in at cursor
                    self.is_double_click = true;
                    self.mb_state.zoom_at_pixel(3.0, px as f64, py as f64);
                    self.mb_render.request_recompute();
                    info!("double click zoom at ({}, {})", px, py);
                } else {
                    // Start of a new click or drag
                    self.is_double_click = false;
                    self.drag_occurred = false;
                    self.drag_axis = None;
                    self.pressed_pos_x = px as f64;
                    self.pressed_pos_y = py as f64;
                    self.drag_last_x = px as f64;
                    self.drag_last_y = py as f64;
                }
            }
        }

        // --- Left button held: real-time pan ---
        if self.input.mouse_held(MouseButton::Left) && !self.is_double_click {
            if let Some((px, py)) = cursor_pixel {
                let px = px as f64;
                let py = py as f64;
                let dist = ((px - self.pressed_pos_x).powi(2)
                    + (py - self.pressed_pos_y).powi(2))
                .sqrt();

                if self.drag_occurred || dist >= DRAG_THRESHOLD {
                    if !self.drag_occurred {
                        // First frame crossing the drag threshold: determine axis lock
                        self.drag_occurred = true;
                        if shift {
                            let adx = (px - self.pressed_pos_x).abs();
                            let ady = (py - self.pressed_pos_y).abs();
                            self.drag_axis = Some(adx >= ady);
                        }
                    }

                    let raw_dx = self.drag_last_x - px;
                    let raw_dy = -(self.drag_last_y - py);
                    let (move_x, move_y) = match self.drag_axis {
                        Some(true) => (raw_dx, 0.0),   // horizontal lock
                        Some(false) => (0.0, raw_dy),  // vertical lock
                        None => (raw_dx, raw_dy),
                    };

                    if move_x != 0.0 || move_y != 0.0 {
                        self.mb_state.move_center(move_x, move_y);
                        self.mb_render.request_recompute();
                    }

                    self.drag_last_x = px;
                    self.drag_last_y = py;
                }
            }
        }

        // --- Left button released ---
        if self.input.mouse_released(MouseButton::Left)
            && !self.drag_occurred
            && !self.is_double_click
        {
            if shift {
                // Shift+click: zoom in at clicked point
                self.mb_state
                    .zoom_at_pixel(3.0, self.pressed_pos_x, self.pressed_pos_y);
                info!("shift-click zoom at ({}, {})", self.pressed_pos_x, self.pressed_pos_y);
            } else {
                // Single click: center on clicked point
                self.mb_state
                    .set_center(self.pressed_pos_x, self.pressed_pos_y);
                info!("click center at ({}, {})", self.pressed_pos_x, self.pressed_pos_y);
            }
            self.mb_render.request_recompute();
        }

        // --- Right click: zoom out at cursor ---
        if self.input.mouse_pressed(MouseButton::Right) {
            if let Some((px, py)) = cursor_pixel {
                self.mb_state.zoom_at_pixel(-3.0, px as f64, py as f64);
            } else {
                self.mb_state.zoom(-3.0);
            }
            self.mb_render.request_recompute();
            info!("right click zoom out");
        }

        // --- Middle click: reset ---
        if self.input.mouse_pressed(MouseButton::Middle) {
            self.auto_zoom_active = false;
            self.mb_state.reset();
            self.mb_render.request_recompute();
            info!("middle click reset");
        }

        // --- Scroll: zoom at cursor (Ctrl = fine zoom) ---
        let (_scroll_x, scroll_y) = self.input.scroll_diff();
        if scroll_y != 0.0 {
            let step = if self.ctrl_held() {
                scroll_y as f64 * 0.4
            } else {
                scroll_y as f64
            };
            if let Some((px, py)) = cursor_pixel {
                self.mb_state.zoom_at_pixel(step, px as f64, py as f64);
            } else {
                self.mb_state.zoom(step);
            }
            self.mb_render.request_recompute();
        }
    }

    fn update_zoom(&mut self) {
        let shift = self.shift_held();

        // = / + key: zoom in (Equal covers both = and + on the same physical key)
        if self.input.key_pressed(KeyCode::Equal) {
            let step = if shift { 0.5 } else { 3.0 };
            self.mb_state.zoom(step);
            self.mb_render.request_recompute();
        }

        // - key: zoom out
        if self.input.key_pressed(KeyCode::Minus) {
            let step = if shift { 0.5 } else { 3.0 };
            self.mb_state.zoom(-step);
            self.mb_render.request_recompute();
        }

        // A: toggle auto zoom
        if self.input.key_pressed(KeyCode::KeyA) {
            self.auto_zoom_active = !self.auto_zoom_active;
            info!("auto zoom: {}", self.auto_zoom_active);
        }

        // Escape: stop auto zoom
        if self.input.key_pressed(KeyCode::Escape) {
            self.auto_zoom_active = false;
        }

        // Apply auto zoom each frame
        if self.auto_zoom_active {
            let result = self.mb_state.zoom(AUTO_ZOOM_STEP);
            if !result {
                self.auto_zoom_active = false;
            }
            self.mb_render.request_recompute();
        }
    }

    fn update_keyboard_move(&mut self) {
        let (key_move, move_x, move_y) =
            if self.input.key_pressed(KeyCode::ArrowUp) || self.input.key_pressed(KeyCode::KeyK) {
                (true, 0.0, 10.0)
            } else if self.input.key_pressed(KeyCode::ArrowDown)
                || self.input.key_pressed(KeyCode::KeyJ)
            {
                (true, 0.0, -10.0)
            } else if self.input.key_pressed(KeyCode::ArrowLeft)
                || self.input.key_pressed(KeyCode::KeyH)
            {
                (true, -10.0, 0.0)
            } else if self.input.key_pressed(KeyCode::ArrowRight)
                || self.input.key_pressed(KeyCode::KeyL)
            {
                (true, 10.0, 0.0)
            } else {
                (false, 0.0, 0.0)
            };

        if key_move {
            if let Some(window) = self.window.as_ref() {
                let scale_factor = window.scale_factor();
                let center_p_pos = PhysicalPosition::new(move_x, move_y);
                let center_offset: LogicalPosition<f64> = center_p_pos.to_logical(scale_factor);
                self.mb_state.move_center(center_offset.x, center_offset.y);
                self.mb_render.request_recompute();
            }
        }
    }

    fn update_info(&mut self) {
        if self.input.key_pressed(KeyCode::KeyI) {
            self.mb_state.toggle_info();
            self.mb_render.request_redraw();
        }

        if self.input.key_pressed(KeyCode::KeyD) {
            println!();
            println!("x: {:.20E}", self.mb_state.center_x().0);
            println!("y: {:.20E}", self.mb_state.center_y().0);
            println!("scale: {:.20E}", self.mb_state.scale().0);
            println!(
                "rendering time: {}.{:03}[sec]",
                self.mb_render.rendering_time.as_secs(),
                self.mb_render.rendering_time.subsec_millis()
            );
        }
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }

        let window = Arc::new(Self::create_window(event_loop));
        let window_size = window.inner_size();
        let surface_texture =
            SurfaceTexture::new(window_size.width, window_size.height, window.clone());
        let pixels = Pixels::new(WINDOW_WIDTH, WINDOW_HEIGHT, surface_texture).unwrap();

        self.window = Some(window);
        self.pixels = Some(pixels);
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        if self.input.process_window_event(&event) {
            self.render(event_loop);
        }
    }

    fn device_event(&mut self, _: &ActiveEventLoop, _: DeviceId, event: DeviceEvent) {
        self.input.process_device_event(&event);
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        self.update(event_loop);
    }

    fn new_events(&mut self, _: &ActiveEventLoop, _: StartCause) {
        self.input.step();
    }
}

fn main() -> Result<(), Error> {
    env_logger::init();

    let event_loop = EventLoop::new().unwrap();
    event_loop.set_control_flow(ControlFlow::Poll);
    event_loop.run_app(&mut App::new()).unwrap();
    Ok(())
}

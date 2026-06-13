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

struct App {
    input: WinitInputHelper,
    window: Option<Arc<Window>>,
    pixels: Option<Pixels<'static>>,
    mb_state: mandelbrot::MandelbrotState,
    mb_render: mandelbrot::MandelbrotRenderer,
    pressed_pos_x: f64,
    pressed_pos_y: f64,
    pressed_time: Instant,
    double_clicked: bool,
    shiftkey_pressed: bool,
    altkey_pressed: bool,
    auto_zoom_param: f64,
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
            double_clicked: false,
            shiftkey_pressed: false,
            altkey_pressed: false,
            auto_zoom_param: 0.0,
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
            self.auto_zoom_param = 0.0;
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

    fn update_mouse(&mut self) {
        if self.input.mouse_pressed(MouseButton::Left) {
            if let Some((pixel_x, pixel_y)) = self.cursor_pixel() {
                let click_interval = self.pressed_time.elapsed().as_millis();
                info!("click interval {}", click_interval);
                if click_interval < 700 {
                    self.double_clicked = true;
                    info!("double clicked");
                    self.mb_state.set_center(pixel_x as f64, pixel_y as f64);
                    self.mb_render.request_recompute();
                } else {
                    self.double_clicked = false;
                    self.pressed_pos_x = pixel_x as f64;
                    self.pressed_pos_y = pixel_y as f64;
                }
                self.pressed_time = Instant::now();
            }
        }

        if self.input.mouse_released(MouseButton::Left) && !self.double_clicked {
            if let Some((released_pos_x, released_pos_y)) = self.cursor_pixel() {
                let (drag_vector_x, drag_vector_y) = (
                    self.pressed_pos_x - released_pos_x as f64,
                    -(self.pressed_pos_y - released_pos_y as f64),
                );
                info!("drag: ({}, {})", drag_vector_x, drag_vector_y);
                self.mb_state.move_center(drag_vector_x, drag_vector_y);
                self.mb_render.request_recompute();
            }
        }
    }

    fn update_zoom(&mut self) {
        let (_scroll_x, scroll_y) = self.input.scroll_diff();
        if scroll_y != 0.0 {
            info!("scroll: {}", scroll_y);
            self.mb_state.zoom(scroll_y as f64);
            self.mb_render.request_recompute();
        }

        if self.input.key_pressed(KeyCode::ShiftLeft) {
            self.shiftkey_pressed = true;
        } else if self.input.key_released(KeyCode::ShiftLeft) {
            self.shiftkey_pressed = false;
        }

        if self.input.key_pressed(KeyCode::AltLeft) {
            self.altkey_pressed = true;
        } else if self.input.key_released(KeyCode::AltLeft) {
            self.altkey_pressed = false;
        }

        let calc_zoom_param = |direction: f64| {
            if self.altkey_pressed {
                (0.4 * direction, true)
            } else if self.auto_zoom_param != 0.0 {
                (0.0, true)
            } else if self.shiftkey_pressed {
                (0.1 * direction, false)
            } else {
                (3.0 * direction, false)
            }
        };

        let (zoom_param, auto_zoom_update) = if self.input.key_pressed(KeyCode::PageUp) {
            calc_zoom_param(1.0)
        } else if self.input.key_pressed(KeyCode::PageDown) {
            calc_zoom_param(-1.0)
        } else {
            (self.auto_zoom_param, false)
        };
        if zoom_param != 0.0 {
            let zoom_result = self.mb_state.zoom(zoom_param);
            if !zoom_result {
                self.auto_zoom_param = 0.0;
            }
            self.mb_render.request_recompute();
        }

        if self.input.key_pressed(KeyCode::Escape) {
            self.auto_zoom_param = 0.0;
        } else if auto_zoom_update {
            self.auto_zoom_param = zoom_param;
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

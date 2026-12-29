use std::collections::HashSet;
use std::sync::Arc;
use std::time::Instant;

use crate::objects::player::{
    DEFAULT_PLAYER_ROT, DEFAULT_PLAYER_RUN_MODIF, DEFAULT_PLAYER_SPEED, ViewMode,
};
use crate::objects::{
    GO,
    player::{MovementDir, Player},
};
use crate::physics::collision::Collider;
use crate::rendering::vulkan::VulkanRender;
use crate::world::World;
use glam::Vec3;
use winit::event::{DeviceEvent, DeviceId, ElementState, MouseButton};
use winit::keyboard::KeyCode;
use winit::keyboard::PhysicalKey;
use winit::window::{CursorGrabMode, Fullscreen};
use winit::{
    application::ApplicationHandler,
    dpi::LogicalSize,
    event::WindowEvent,
    event_loop::{ActiveEventLoop, EventLoop},
    window::{Window, WindowId},
};

const MOVEMENT_KEYS: [KeyCode; 6] = [
    KeyCode::KeyW,
    KeyCode::KeyA,
    KeyCode::KeyS,
    KeyCode::KeyD,
    KeyCode::Space,
    KeyCode::ControlLeft,
];

pub struct App {
    pub title: String,
    pub height: u32,
    pub width: u32,
    pub window: Option<Arc<Window>>,
    pub renderer: Option<VulkanRender>,
    pub world: World,
    pub player: Player,
    pub last_frame: Instant,
    pub pressed_keys: HashSet<KeyCode>,
    pub last_mouse_position: Option<(f32, f32)>,
    pub is_fullscreen: bool,
    pub is_mouse_captured: bool,
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        event_loop.set_control_flow(winit::event_loop::ControlFlow::Poll);
        let window = Arc::new(
            event_loop
                .create_window(
                    Window::default_attributes()
                        .with_title(self.title.as_str())
                        .with_inner_size(LogicalSize::new(self.width, self.height)),
                )
                .unwrap(),
        );
        self.renderer = Some(VulkanRender::new(
            event_loop,
            &window,
            &self.world.chunk_objects(),
            &self.player.camera,
        ));
        self.window = Some(window);
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: WindowId,
        event: WindowEvent,
    ) {
        let renderer = self.renderer.as_mut().unwrap();
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::RedrawRequested => {
                let now = Instant::now();
                let dt = now.duration_since(self.last_frame).as_secs_f32();
                self.last_frame = now;
                renderer.draw(
                    &self.world.chunk_objects(),
                    &self.player.camera,
                    self.window.as_ref().unwrap().inner_size(),
                );
                self.world.update(&mut self.player, dt);
                self.handle_player_move();
            }
            WindowEvent::Resized(size) => {
                renderer.resize(size, &self.world.chunk_objects(), &self.player.camera);
            }
            WindowEvent::KeyboardInput { event, .. } => {
                let PhysicalKey::Code(key) = event.physical_key else {
                    return;
                };
                self.keyboard_input(key, event.state);
            }
            WindowEvent::CursorMoved { position, .. } => {
                self.move_cursor(position.x as f32, position.y as f32);
            }
            WindowEvent::MouseInput { button, .. } => {
                self.mouse_input(button);
            }
            _ => return,
        };
    }

    fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop) {
        if let Some(window) = &self.window {
            window.request_redraw();
        }
    }

    fn device_event(
        &mut self,
        _event_loop: &ActiveEventLoop,
        _device_id: DeviceId,
        event: DeviceEvent,
    ) {
        if !self.is_mouse_captured {
            return;
        }

        match event {
            DeviceEvent::MouseMotion { delta } => {
                self.player.rotate(delta.0 as f32, delta.1 as f32);
            }
            _ => return,
        }
    }
}

impl App {
    pub fn new(title: String, height: u32, width: u32) -> Self {
        let spawn_pos = Vec3::new(150.0, 150.0, -80.0);
        Self {
            title,
            height,
            width,
            window: None,
            renderer: None,
            player: Player::new(
                spawn_pos,
                DEFAULT_PLAYER_ROT,
                1.8,
                DEFAULT_PLAYER_SPEED * 10.0,
                DEFAULT_PLAYER_RUN_MODIF,
                Collider::Capsule {
                    center_a: Vec3::Y * 0.35,
                    center_b: Vec3::Y * (1.8 - 0.35),
                    radius: 0.25,
                },
                ViewMode::FirstPerson,
            ),
            world: World::new(5, 2, spawn_pos),
            last_frame: Instant::now(),
            pressed_keys: HashSet::new(),
            last_mouse_position: None,
            is_fullscreen: false,
            is_mouse_captured: false,
        }
    }

    fn handle_fullscreen(&mut self) {
        let Some(window) = &self.window else { return };
        if self.is_fullscreen {
            self.is_fullscreen = false;
            window.set_fullscreen(None);
        } else {
            self.is_fullscreen = true;
            window.set_fullscreen(Some(Fullscreen::Borderless(None)));
        }
    }

    pub fn keyboard_input(&mut self, key: KeyCode, state: ElementState) {
        if state == ElementState::Pressed {
            self.pressed_keys.insert(key);
            match key {
                KeyCode::ShiftLeft => self.player.switch_running(),
                KeyCode::F11 => self.handle_fullscreen(),
                KeyCode::Escape => {
                    if self.is_mouse_captured {
                        self.set_cursor_grab(false);
                    }
                }
                _ => return,
            }
        } else {
            if MOVEMENT_KEYS.contains(&key) {
                self.stop_player(key);
            }
            self.pressed_keys.remove(&key);
            if key == KeyCode::ShiftLeft {
                self.player.switch_running();
            }
        };
    }

    pub fn handle_player_move(&mut self) {
        if self.pressed_keys.contains(&KeyCode::KeyW) {
            self.player.mv(MovementDir::Forward);
        }

        if self.pressed_keys.contains(&KeyCode::KeyA) {
            self.player.mv(MovementDir::Left);
        }

        if self.pressed_keys.contains(&KeyCode::KeyD) {
            self.player.mv(MovementDir::Right);
        }

        if self.pressed_keys.contains(&KeyCode::KeyS) {
            self.player.mv(MovementDir::Backward);
        }

        if self.pressed_keys.contains(&KeyCode::Space) {
            self.player.mv(MovementDir::Up);
        }

        if self.pressed_keys.contains(&KeyCode::ControlLeft) {
            self.player.mv(MovementDir::Down);
        }
    }

    pub fn stop_player(&mut self, key: KeyCode) {
        match key {
            KeyCode::KeyW => self.player.stop(MovementDir::Forward),
            KeyCode::KeyS => self.player.stop(MovementDir::Backward),
            KeyCode::KeyA => self.player.stop(MovementDir::Left),
            KeyCode::KeyD => self.player.stop(MovementDir::Right),
            _ => return,
        }
    }

    fn move_cursor(&mut self, x: f32, y: f32) {
        if let Some((last_x, last_y)) = self.last_mouse_position {
            let dx = x - last_x;
            let dy = y - last_y;
            self.player.rotate(dx, dy);

            if let Some(window) = &self.window {
                window.request_redraw();
            }
        }
    }

    fn mouse_input(&mut self, button: MouseButton) {
        if button == MouseButton::Left {
            if !self.is_mouse_captured {
                self.set_cursor_grab(true);
            }
        }
    }

    fn set_cursor_grab(&mut self, capture: bool) {
        let Some(window) = &self.window else { return };

        if capture {
            if window.set_cursor_grab(CursorGrabMode::Locked).is_err() {
                return;
            };
            window.set_cursor_visible(false);
            self.is_mouse_captured = true;
        } else {
            if window.set_cursor_grab(CursorGrabMode::None).is_err() {
                return;
            };
            window.set_cursor_visible(true);
            self.is_mouse_captured = false;
        }
    }
}

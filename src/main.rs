pub mod app;
pub mod objects;
pub mod physics;
pub mod rendering;
pub mod world;

use crate::app::App;

use winit::event_loop::EventLoop;

pub fn main() {
    let event_loop = EventLoop::new().unwrap();
    let mut app = App::new("Engine".to_string(), 1280, 720);
    event_loop.run_app(&mut app).unwrap();
}

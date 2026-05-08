pub mod render {
    use std::sync::Arc;
    use winit::{
        application::ApplicationHandler, evnet::*, event_loop::{ActiveEventLoop, EventLoop}, keyboard::{KeyCode , PhysicalKey} ,window::Window
    };
    use wasm_bindgen::prelude::*;
    use winit::platform::web::EventLoopExtWebSys;
    pub struct State {
        surface: wgpu::Surface<'static>,
        device: wgpu::Device,
        queue: wgpu::Queue,
        config: wgpu::SurfaceConfiguration,
        is_surface_configured: bool,
        widnow: Arc<Window>
    }
    mod render;
    mod window;
}

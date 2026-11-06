pub mod webgpu;

#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::*;

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen(start)]
pub fn web_run() {
    std::panic::set_hook(Box::new(console_error_panic_hook::hook));
    let _ = console_log::init_with_level(log::Level::Info);
    wasm_bindgen_futures::spawn_local(async move {
        let event_loop = match winit::event_loop::EventLoop::new(){
            Ok(el) => el,
            Err(e) => {
                log::warn!("Event loop already running {:?}",e);
                return;
            }
        };

        // 💡 winit 0.30 方式のウィンドウ作成
        let window_attributes = winit::window::Window::default_attributes()
            .with_title("Quarth_media_engine Alpha");
        let window = std::sync::Arc::new(event_loop.create_window(window_attributes).unwrap());

        use winit::platform::web::WindowExtWebSys;
        if let Some(canvas) = window.canvas() {
            if let Some(web_window) = web_sys::window() {
                if let Some(document) = web_window.document() {
                    if let Some(body) = document.body() {
                        let _ = body.append_child(&canvas);
                    }
                }
            }
        }

        let mut engine = webgpu::window::RenderEngine::new(window).await;
        #[cfg(target_arch = "wasm32")]
        {
            if let Some(web_window) = web_sys::window() {
            let width = web_window.inner_width().unwrap().as_f64().unwrap() as u32;
            let height = web_window.inner_height().unwrap().as_f64().unwrap() as u32;
            engine.w_resize(winit::dpi::PhysicalSize::new(width, height));
        }
    }
        // 💡 match のネスト構造を正確に調整
        let _ = event_loop.run(move |event, window_target| match event {
            // 外側: winit::event::Event の判定
            winit::event::Event::WindowEvent { event, .. } => match event {
                // 内側: winit::event::WindowEvent の判定
                winit::event::WindowEvent::Resized(new_size) => {
                    engine.w_resize(new_size);
                }
                winit::event::WindowEvent::RedrawRequested => {
                    engine.update();
                    if let Err(e) = engine.render() {
                        log::error!("Render error: {:?}", e);
                    }
                }
                winit::event::WindowEvent::CloseRequested => {
                    window_target.exit();
                }
                _ => {}
            },
            winit::event::Event::AboutToWait => {
                // 再描画の要求などが必要な場合はここに記述
            }
            _ => {}
        });
    });
}
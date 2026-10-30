pub mod webgpu;

//ぶっちゃけあとで掃除する
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::*;
#[cfg(target_arch = "wasm32")]
use winit::event_loop;

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen(start)]
pub fn web_run() {
    std::panic::set_hook(Box::new(console_error_panic_hook::hook));
    console_log::init_with_level(log::Level::Info).expect("Failed to initialize logging");
    //wasm非同期タスク

    wasm_bindgen_futures::spawn_local(async move {
        let event_loop = winit::event_loop::EventLoop::new().unwrap();
        #[allow(deprecated)]
        let window = winit::window::WindowBuilder::new()
            .with_title("Quarth_media_engine Alpha")
            .build(&event_loop)
            .unwrap();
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
        //event loop
        let _ = event_loop.run(move |event, window_target| match event {
            winit::event::Event::WindowEvent { event, .. } => match event {
                winit::event::WindowEvent::Resized(new_size) => {
                    engine.w_resize(new_size);
                }
                winit::event::WindowEvent::RedrawRequested => {
                    engine.update();
                    match engine.render() {
                        Ok(_) => {}
                        Err(e) => log::error!("Render error {:?}", e),
                    }
                }
                winit::event::WindowEvent::CloseRequested => {
                    window_target.exit();
                }
                _ => {}
                winit::event::Event::AboutToWait => {
                    //再描画
                }
                _ => {}
            },
        });
    });
}

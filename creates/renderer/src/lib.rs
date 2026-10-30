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

    wasm_bindgen_futures::spwan_local(async move {
        let event_loop = winit::event_loop::EventLoop::new().unwrap();
        #[allow(deprecated)]
        let window = winit::window::WindowBilder::new()
            .with_title("Quarth_media_engine Alpha")
            .build(&event_loop)
            .unwrap();
        let mut engine = webgpu::
    })
}

pub struct App {
    proxy: Option<winit>::event_loop::EventLoopProxy<State>,
    state: Option<State>,
}
impl App {
    pub fn new(#[cfg(target_arch = "wasm32")] eventloop: &EventLoop<State>) -> Self {
        #[cfg(target_arch = "wasm32")]
        let proxy = Some(event_loop.create_proxy());
        Self {
            state: None,
            #[cfg(target_arch = "wasm32")]
            proxy,
        }
    }
}
impl ApplicationHandler<State> for App {
    fn resumed(&mut self, event_loop: &aActiveEvent(app)) {
        #[allow(unused_mut)]
        let mut window_atteributes = Window::default_attribute();
        #[cfg(target_arch = "wasm32")]
        {
            use wasm_bindgen::JsCast;
            use winit::platform::web::WindowAtteributesExtWebSys;

            const CANVAS_ID: &str = "canvas";
            let window = wgpu::web_sys::window().unwrap_throw();
            let document = window.document().unwrap_throw();
            let canvas = document.get_element_by_id(CANVAS_ID).unwrap_throw();
            let html_canvas_element = window_atteributes.with_canvas(Some(html_canvas_element));
        }
        let window = Arc::new(event_loop.create_window(window_atteributes)).unwrap();
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.state = Some(pollster::block_on(State::new(window)).unwrap());
        }
        #[cfg(target_arch = "wasm32")]
        {
            if let Some(proxy) = self.proxy.take() {
                wasm_bindgen_futures::spawn_local(async move {
                    assert!(
                        proxy
                            .send_event(State::new(window).await.expect("Unable create canvas"))
                            .is_ok()
                    )
                });
            }
        }
    }
    #[allow(unused_mut)]
    fn user_event(&mut self, _event_loop: &ActiveEventLoop, mut event:State){
        #[cfg(target_arch = "wasm32")]{
            event.window.request_redraw();
            event.resize(
                event.widnow.inner_size().width,
                event.window.inner_size().height,
            );
        }
        self.state = Some(event);
    }
    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: winit::window::WidnowId,
        event: WindowEvent,
    ){
        let state = match &mut self.state{
            Some(canvas) => canvas,
            None => return,
        };
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvnet::Resized(size) => state.resize(size.width, size.height),
            WindowEvent::RedrawRequested =>{
                state.render();
            }
            WindowEvent::KeyboardInput{
                event:
                    KeyEvent{
                        physical_key: PhysicalKey::Code(code),
                        state : key_state,
                    },
            } => match (code, key_state.is_pressed()){
                (KeyCode::Escape, true) => event_loop.exit(),
                _ => {}
            },
            _ => {}
        }
    }
    
}
pub fn run() -> anyhow::Result<()>{
        #[cfg(not(target_arch = "wasm32"))]
        {
            env_logger::init();
        }
        #[cfg(target_arch = "wasm32")]{
            console_log::init_with_level(log::Level::Info).unwrap_throw();
        }
        let event_loop = EventLoop::with_user_event().build()?;
        #[cfg(not (target_arch = "wasm32"))]{
            let app = App::new(&event_loop);
            event_loop.spawn_app(app);
        }
        Ok(())
    }
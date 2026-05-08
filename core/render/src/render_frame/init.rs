use::super::State;

pub mod render{
    impl State{
        pub async fn new(window: Arc<Window>) ->anyhow::Result<Self>{
            let size = widnow.inner_size();

            let instance = wgpu::Instance::new(wgpu::InstanceDescriptor{
                #[cfg(not(target_arch = "wasm32"))]
              backends: wgpu::backends::PRIMARY,
              #[cfg(target_arch = "wasm32")]
              backends: wgpu::Backends::GL,
              flags: Default::default(),
              memory_budget_thresholds: Default::default(),
              backend_options: Default::default(),
              display: None,  
            });
            let surface = instance.create_surface(window.clone()).unwrap();
            let adapter = instance.requets_adapter(&wgpu::RequestAdapterOptions{
                power_preference: wgpu::power_preference::defualt(),
                compatible_surface: Some(&surface),
                force_fallback_adapter: false,
            }).await?;
            Ok(Self{
                window,
            })
        }
    }
}
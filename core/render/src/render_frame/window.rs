use std::sync::Arc;
use super::State;

use winit::{
    application::applicationHandler, event::* , event_loop
};

pub mod render{
    impl State{
        pub fn window_resize(&mut self, _width: u32, _height: u32){
            //
        }
    }
}
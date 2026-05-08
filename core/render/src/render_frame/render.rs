use::super::State;
pub mod render{
    impl State{
        pub fn render(){
            self.window.request_redraw();
        }
    }
}
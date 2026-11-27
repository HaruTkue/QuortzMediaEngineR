use egui::{Align2, CentralPanel, SidePanel, TopBottomPanel, Vec2};
use winit::{
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoop},
    window::WindowBuilder,
};

#[derive(PartialEq)]
enum EditorState {
    Launcher,      // 最初の画面 (新規作成 / 既存プロジェクト選択)
    CreateProject, // 新規作成の詳細入力画面
    MainEditor,    // メインのエディタ画面
}

struct EditorApp {
    state: EditorState,
    project_name: String,
    project_path: String,
}

impl Default for EditorApp {
    fn default() -> Self {
        Self {
            state: EditorState::Launcher,
            project_name: String::new(),
            project_path: String::new(),
        }
    }
}

fn main() {
    println!("Hello, world!");
}

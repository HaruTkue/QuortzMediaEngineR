use crate::ui;

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum EditorState {
    StartScreen,
    NewProject,
    Workspace,
}

pub struct EditorApp {
    pub state: EditorState,
    pub project_name: String, // プロジェクト名などの共有状態
}

impl Default for EditorApp {
    fn default() -> Self {
        Self {
            state: EditorState::StartScreen,
            project_name: String::new(),
        }
    }
}

impl EditorApp {
    pub fn update(&mut self, ctx: &egui::Context) {
        // 現在のステートに応じて、各モジュールの描画関数を呼び出す
        match self.state {
            EditorState::StartScreen => ui::start::show(self, ctx),
            EditorState::NewProject => ui::new_project::show(self, ctx),
            EditorState::Workspace => ui::workspace::show(self, ctx),
        }
    }
}

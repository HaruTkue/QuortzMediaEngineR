use tauri::{AppHandle , Manager ,WindowBuilder, WindowUrl};

pub fn run_editor_ui(){
    tauri::Builder::default()
    .invoke_handler(tauri::generate_handler![
        greet,
        start_engine_request
    ])
    //.run(tauri::generate_context!())
    .except("wrror while running tauri application");
}

#[tauri::command]
async fn open_editor(app: AppHandle){
    // 1. maineditor
    let editor_window = WindowBuilder::new(
        &app, 
        "main-editor",
        WindowUrl::App("editor.html".into()),
    ).title("QME-Editor")
    .inner_size(1200, 800)
    .resizable(true)
    .build()
    .unwrap();

    if let(launcher) = app.get_window("main"){
        launcher.close().unwrap();
    }
}

#[tauri::command]
fn greet(name :&str) -> String{
    format!("Hellotauri" , name)
}
#[tauri::command]
fn start_engine_request(){
    //render
}
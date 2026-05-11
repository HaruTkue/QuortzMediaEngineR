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
fn greet(name :&str) -> String{
    format!("Hellotauri" , name)
}
#[tauri::command]
fn start_engine_request(){
    //render
}
use crate::model::Library;

#[tauri::command]
pub async fn get_library() -> Result<Library, String> {
    Ok(Library::default())
}

#[tauri::command]
pub async fn refresh_lists(force: bool) -> Result<Library, String> {
    let _ = force;
    Ok(Library::default())
}

#[tauri::command]
pub async fn add_game(name: String) -> Result<Library, String> {
    let _ = name;
    Ok(Library::default())
}

#[tauri::command]
pub async fn remove_game(id: String) -> Result<Library, String> {
    let _ = id;
    Ok(Library::default())
}

#[tauri::command]
pub async fn open_link(url: String) -> Result<(), String> {
    let _ = url;
    Ok(())
}

use crate::models::TodoList;
use anyhow::Result;
use std::path::PathBuf;

fn data_path() -> PathBuf {
    let dir = dirs::data_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("nigirimesi");
    std::fs::create_dir_all(&dir).ok();
    dir.join("todos.json")
}

pub fn save(todolist: &TodoList) -> Result<()> {
    let json = serde_json::to_string_pretty(&todolist)?;
    std::fs::write(data_path(), json)?;
    Ok(())
}

pub fn load() -> Result<TodoList> {
    let path = data_path();
    if !path.exists() {
        return Ok(TodoList::new());
    }
    let json = std::fs::read_to_string(path)?;
    let todolist: TodoList = serde_json::from_str(&json)?;
    Ok(todolist)
}

use crate::models::TodoList;
use anyhow::Result;

pub fn save(todolist: &TodoList) -> Result<()> {
    let json = serde_json::to_string(&todolist)?;
    std::fs::write("todos.json", json)?;
    Ok(())
}

pub fn load() -> Result<TodoList> {
    if !std::path::Path::new("todos.json").exists() {
        return Ok(TodoList::new());
    }
    let json = std::fs::read_to_string("todos.json")?;
    let todolist: TodoList = serde_json::from_str(&json)?;
    Ok(todolist)
}

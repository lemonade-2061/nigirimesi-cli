use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
#[derive(Serialize, Deserialize)]
pub enum Priority {
    High,
    Medium,
    Low,
}
#[derive(Serialize, Deserialize)]
pub struct TodoItems {
    pub id: Uuid,
    pub title: String,
    pub priority: Priority,
    pub note: Option<String>,
    pub date: Option<DateTime<Utc>>,
    pub completed: bool,
}
#[derive(Serialize, Deserialize)]
pub struct TodoList {
    pub items: Vec<TodoItems>,
}

impl TodoItems {
    pub fn new(title: String, priority: Priority) -> Self {
        Self {
            id: Uuid::new_v4(),
            title,
            priority,
            note: None,
            date: None,
            completed: false,
        }
    }
    pub fn complete(&mut self) {
        self.completed = true;
    }
}

impl TodoList {
    pub fn new() -> Self {
        Self { items: Vec::new() }
    }
    pub fn add_todo(&mut self, title: String, priority: Priority) {
        let item = TodoItems::new(title, priority);
        self.items.push(item);
    }
    pub fn remove_todo(&mut self, id: Uuid) {
        self.items.retain(|item| item.id != id);
    }
    pub fn lis(&self) -> &Vec<TodoItems> {
        &self.items
    }
    pub fn get(&self, id: Uuid) -> Option<&TodoItems> {
        self.items.iter().find(|item| item.id == id)
    }
    pub fn complete_todo(&mut self, id: Uuid) {
        if let Some(item) = self.items.iter_mut().find(|item| item.id == id) {
            item.complete();
        }
    }
}

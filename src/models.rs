use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Priority {
    High,
    Medium,
    Low,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Todo {
    pub id: Option<i64>,
    pub title: String,
    pub priority: Priority,
    pub done: bool,
}

#[derive(Serialize, Deserialize)]
pub struct TodoList {
    pub items: Vec<Todo>,
}

impl Todo {
    pub fn new(title: String, priority: Priority) -> Self {
        Self {
            id: None,
            title,
            priority,
            done: false,
        }
    }
}

impl TodoList {
    pub fn new() -> Self {
        Self { items: Vec::new() }
    }

    pub fn add(&mut self, title: String, priority: Priority) {
        self.items.push(Todo::new(title, priority));
    }
}

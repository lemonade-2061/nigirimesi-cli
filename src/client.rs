use crate::models::{Priority, Todo, TodoList};
use anyhow::Result;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
struct ApiTodo {
    id: i64,
    title: String,
    priority: String,
    done: bool,
}

#[derive(Serialize)]
struct CreateBody {
    title: String,
    priority: String,
}

#[derive(Serialize)]
struct UpdateBody {
    title: String,
    priority: String,
    done: bool,
}

fn priority_to_str(p: &Priority) -> &str {
    match p {
        Priority::High => "High",
        Priority::Medium => "Medium",
        Priority::Low => "Low",
    }
}

fn str_to_priority(s: &str) -> Priority {
    match s {
        "High" => Priority::High,
        "Low" => Priority::Low,
        _ => Priority::Medium,
    }
}

fn api_to_todo(a: ApiTodo) -> Todo {
    Todo {
        id: Some(a.id),
        title: a.title,
        priority: str_to_priority(&a.priority),
        done: a.done,
    }
}

pub struct ApiClient {
    base_url: String,
    http: reqwest::blocking::Client,
}

impl ApiClient {
    pub fn new(base_url: &str) -> Self {
        Self {
            base_url: base_url.trim_end_matches('/').to_string(),
            http: reqwest::blocking::Client::new(),
        }
    }

    pub fn fetch_all(&self) -> Result<TodoList> {
        let todos: Vec<ApiTodo> = self
            .http
            .get(format!("{}/todos", self.base_url))
            .send()?
            .error_for_status()?
            .json()?;
        Ok(TodoList {
            items: todos.into_iter().map(api_to_todo).collect(),
        })
    }

    pub fn create(&self, todo: &Todo) -> Result<Todo> {
        let body = CreateBody {
            title: todo.title.clone(),
            priority: priority_to_str(&todo.priority).to_string(),
        };
        let resp: ApiTodo = self
            .http
            .post(format!("{}/todos", self.base_url))
            .json(&body)
            .send()?
            .error_for_status()?
            .json()?;
        Ok(api_to_todo(resp))
    }

    pub fn update(&self, todo: &Todo) -> Result<Todo> {
        let id = todo.id.ok_or_else(|| anyhow::anyhow!("no id"))?;
        let body = UpdateBody {
            title: todo.title.clone(),
            priority: priority_to_str(&todo.priority).to_string(),
            done: todo.done,
        };
        let resp: ApiTodo = self
            .http
            .put(format!("{}/todos/{}", self.base_url, id))
            .json(&body)
            .send()?
            .error_for_status()?
            .json()?;
        Ok(api_to_todo(resp))
    }

    pub fn delete(&self, id: i64) -> Result<()> {
        self.http
            .delete(format!("{}/todos/{}", self.base_url, id))
            .send()?
            .error_for_status()?;
        Ok(())
    }
}

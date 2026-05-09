mod app;
mod client;
mod models;
mod storage;
mod ui;
use crate::app::{App, Mode};
use crate::client::ApiClient;
use ratatui::widgets::TableState;
use std::io;

const API_URL: &str = "http://localhost:3000";

fn main() -> io::Result<()> {
    let api = ApiClient::new(API_URL);

    let (todolist, api) = match api.fetch_all() {
        Ok(list) => (list, Some(api)),
        Err(_) => {
            let list = storage::load().unwrap_or_else(|_| models::TodoList::new());
            (list, None)
        }
    };

    let selected = if todolist.items.is_empty() {
        None
    } else {
        Some(0)
    };

    let mut terminal = ratatui::init();

    let mode_label = if api.is_some() { "API" } else { "local" };

    let mut app = App {
        todolist,
        table_state: TableState::default().with_selected(selected),
        mode: Mode::Normal,
        input: String::new(),
        exit: false,
        api,
        status_msg: format!("mode: {mode_label}"),
    };

    let app_result = app.run(&mut terminal);

    ratatui::restore();

    if app.api.is_none() {
        if let Err(e) = storage::save(&app.todolist) {
            eprintln!("保存失敗: {e}");
        }
    }

    app_result
}

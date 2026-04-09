mod app;
mod models;
mod storage;
mod ui;
use crate::app::{App, Mode};
use crate::models::TodoList;
use std::io;

fn main() -> io::Result<()> {
    let mut terminal = ratatui::init();

    let mut app = App {
        todolist: TodoList::new(),
        selected: 0,
        mode: Mode::Normal,
        input: String::new(),
        exit: false,
    };

    let app_result = app.run(&mut terminal);

    ratatui::restore();
    app_result
}

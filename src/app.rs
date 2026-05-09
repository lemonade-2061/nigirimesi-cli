use crate::client::ApiClient;
use crate::models::{Priority, TodoList};
use crossterm::event::{self, Event, KeyCode};
use ratatui::DefaultTerminal;
use ratatui::Frame;
use ratatui::widgets::TableState;
use std::io;

pub struct App {
    pub todolist: TodoList,
    pub table_state: TableState,
    pub mode: Mode,
    pub input: String,
    pub exit: bool,
    pub api: Option<ApiClient>,
    pub status_msg: String,
}

pub enum Mode {
    Normal,
    Insert,
    SelectPriority,
}

impl App {
    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> io::Result<()> {
        while !self.exit {
            terminal.draw(|frame| self.draw(frame))?;
            if let Event::Key(key) = event::read()? {
                match self.mode {
                    Mode::Normal => match key.code {
                        KeyCode::Char('q') => self.exit = true,
                        KeyCode::Char('j') => self.select_next(),
                        KeyCode::Char('k') => self.select_previous(),
                        KeyCode::Char(' ') => self.toggle_done(),
                        KeyCode::Char('a') => self.mode = Mode::Insert,
                        KeyCode::Char('d') => self.delete(),
                        _ => {}
                    },
                    Mode::Insert => match key.code {
                        KeyCode::Char(c) => self.input.push(c),
                        KeyCode::Backspace => {
                            self.input.pop();
                        }
                        KeyCode::Enter => {
                            if !self.input.is_empty() {
                                self.mode = Mode::SelectPriority;
                            }
                        }
                        KeyCode::Esc => {
                            self.input.clear();
                            self.mode = Mode::Normal;
                        }
                        _ => {}
                    },
                    Mode::SelectPriority => match key.code {
                        KeyCode::Char('1') => self.add_todo(Priority::High),
                        KeyCode::Char('2') => self.add_todo(Priority::Medium),
                        KeyCode::Char('3') => self.add_todo(Priority::Low),
                        KeyCode::Esc => {
                            self.input.clear();
                            self.mode = Mode::Normal;
                        }
                        _ => {}
                    },
                }
            }
        }

        Ok(())
    }

    fn select_next(&mut self) {
        let len = self.todolist.items.len();
        if len == 0 {
            return;
        }
        let i = match self.table_state.selected() {
            Some(i) => (i + 1) % len,
            None => 0,
        };
        self.table_state.select(Some(i));
    }

    fn select_previous(&mut self) {
        let len = self.todolist.items.len();
        if len == 0 {
            return;
        }
        let i = match self.table_state.selected() {
            Some(i) => (i + len - 1) % len,
            None => 0,
        };
        self.table_state.select(Some(i));
    }

    fn toggle_done(&mut self) {
        if let Some(i) = self.table_state.selected() {
            if let Some(todo) = self.todolist.items.get_mut(i) {
                todo.done = !todo.done;
                if let Some(api) = &self.api {
                    let todo = todo.clone();
                    match api.update(&todo) {
                        Ok(updated) => self.todolist.items[i] = updated,
                        Err(e) => self.status_msg = format!("API error: {e}"),
                    }
                }
            }
        }
    }

    pub fn draw(&mut self, frame: &mut Frame) {
        crate::ui::draw(self, frame);
    }

    fn add_todo(&mut self, priority: Priority) {
        let mut todo = crate::models::Todo::new(self.input.clone(), priority);
        if let Some(api) = &self.api {
            match api.create(&todo) {
                Ok(created) => todo = created,
                Err(e) => self.status_msg = format!("API error: {e}"),
            }
        }
        self.todolist.items.push(todo);
        self.input.clear();
        self.mode = Mode::Normal;
    }

    fn delete(&mut self) {
        if let Some(i) = self.table_state.selected() {
            if i < self.todolist.items.len() {
                let todo = &self.todolist.items[i];
                if let (Some(api), Some(id)) = (&self.api, todo.id) {
                    if let Err(e) = api.delete(id) {
                        self.status_msg = format!("API error: {e}");
                        return;
                    }
                }
                self.todolist.items.remove(i);
                if self.todolist.items.is_empty() {
                    self.table_state.select(None);
                } else if i >= self.todolist.items.len() {
                    self.table_state.select(Some(self.todolist.items.len() - 1));
                }
            }
        }
    }
}

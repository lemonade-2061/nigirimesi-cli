use crate::models::TodoList;
use ratatui::DefaultTerminal;
use ratatui::Frame;
use std::io;

pub struct App {
    pub todolist: TodoList,
    pub selected: usize,
    pub mode: Mode,
    pub input: String,
    pub exit: bool,
}

pub enum Mode {
    Normal,
    Insert,
}

impl App {
    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> io::Result<()> {
        while !self.exit {
            terminal.draw(|frame| self.draw(frame))?;
        }

        Ok(())
    }

    pub fn draw(&self, frame: &mut Frame) {
        frame.render_widget(self, frame.area());
    }
}

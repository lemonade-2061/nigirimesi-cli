use crate::app::{App, Mode};
use ratatui::Frame;
use ratatui::layout::{Constraint, Direction, Layout};
use ratatui::style::{Color, Modifier, Style};
use ratatui::widgets::{Block, Borders, Paragraph, Row, Table};

pub fn draw(app: &mut App, frame: &mut Frame) {
    let rows: Vec<Row> = app
        .todolist
        .items
        .iter()
        .map(|todo| {
            let mark = if todo.done { "✓" } else { " " };
            Row::new(vec![
                mark.to_string(),
                todo.title.clone(),
                format!("{:?}", todo.priority),
            ])
        })
        .collect();

    let has_status = !app.status_msg.is_empty();
    let constraints = if has_status {
        vec![
            Constraint::Min(5),
            Constraint::Length(3),
            Constraint::Length(1),
        ]
    } else {
        vec![Constraint::Min(5), Constraint::Length(3)]
    };

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints(constraints)
        .split(frame.area());

    let widths = [
        Constraint::Length(4),
        Constraint::Min(10),
        Constraint::Length(10),
    ];

    let table = Table::new(rows, widths)
        .header(
            Row::new(vec!["Done", "Title", "Priority"])
                .style(Style::default().add_modifier(Modifier::BOLD)),
        )
        .block(Block::default().title(" Todos ").borders(Borders::ALL))
        .row_highlight_style(
            Style::default()
                .bg(Color::DarkGray)
                .add_modifier(Modifier::BOLD),
        )
        .highlight_symbol(">> ");

    let bottom = match app.mode {
        Mode::SelectPriority => Paragraph::new(" 1: High  2: Medium  3: Low  Esc: cancel")
            .block(Block::default().title(" Priority ").borders(Borders::ALL)),
        _ => Paragraph::new(app.input.as_str())
            .block(Block::default().title(" Input ").borders(Borders::ALL)),
    };
    frame.render_widget(bottom, chunks[1]);

    frame.render_stateful_widget(table, chunks[0], &mut app.table_state);

    if has_status {
        let status = Paragraph::new(app.status_msg.as_str())
            .style(Style::default().fg(Color::Yellow));
        frame.render_widget(status, chunks[2]);
    }
}

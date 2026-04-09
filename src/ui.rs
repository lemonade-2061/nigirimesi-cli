use crate::app::App;
use ratatui::{prelude::Line, widgets::Widget};

impl Widget for &App {
    fn render(self, area: ratatui::prelude::Rect, buf: &mut ratatui::prelude::Buffer)
    where
        Self: Sized,
    {
        //Render a title in the top of the layout
        Line::from("Process overview").render(area, buf);
    }
}

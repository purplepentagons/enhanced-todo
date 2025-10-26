use std::io;

use ratatui::symbols::border;
use ratatui::widgets::*;
use ratatui::layout::*;
use ratatui::buffer::Buffer;
use ratatui::{DefaultTerminal, Frame};
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};

#[derive(Debug, Default)]
pub struct App {
	exit: bool
}

impl App {
	pub fn run(&mut self, terminal: &mut DefaultTerminal) -> io::Result<()> {
		while !self.exit {
			terminal.draw(|frame| self.draw(frame))?;
			self.handle_events()?;
		};
		Ok(())
	}

	fn draw(&self, frame: &mut Frame) {
		frame.render_widget(self, frame.area());
	}

	fn handle_events(&mut self) -> io::Result<()> {
		match event::read()? {
			Event::Key(key_event) if key_event.kind == KeyEventKind::Press => {
				self.handle_key_event(key_event)
			}
			_ => {}
		};
		Ok(())
	}

	fn handle_key_event(&mut self, key_event: KeyEvent) {
		match key_event.code {
			KeyCode::Char('q') => self.exit(),
			_ => {}
		}
	}

	fn exit(&mut self) {
		self.exit = true;
	}
}

impl Widget for &App {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let app_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints(vec![
            Constraint::Percentage(100),
            Constraint::Min(1)
        ]).split(area);
		
        let task_layout = Layout::default()
            .direction(Direction::Horizontal)
            .constraints(vec![
                Constraint::Percentage(20),
                Constraint::Percentage(80)
            ]).split(app_layout[0]);
			
		let border_type = border::ROUNDED;

		Paragraph::new("vim command test")
			.render(app_layout[1],buf);

		Paragraph::new("task list")
			.block(Block::bordered().border_set(border_type))
			.render(task_layout[0],buf);

		Paragraph::new("task contents")
			.block(Block::bordered().border_set(border_type))
			.render(task_layout[1],buf);
    }
}

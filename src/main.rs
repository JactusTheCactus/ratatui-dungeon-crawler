use {
	color_eyre::{
		Result,
		install,
	},
	crossterm::event::{
		Event,
		KeyCode,
		KeyEvent,
		KeyEventKind,
		read,
	},
	enum_cycling::EnumCycle,
	enum_cycling_derive::EnumCycle,
	ratatui::{
		DefaultTerminal,
		Frame,
		init,
		layout::{
			Constraint::Fill,
			Direction::{
				Horizontal,
				Vertical,
			},
			Layout,
		},
		restore,
		style::{
			Color,
			Modifier,
			Style,
		},
		widgets::{
			Block,
			Borders,
			List,
			ListItem,
		},
	},
};
fn main() -> Result<()> {
	install()?;
	let terminal = init();
	let mut app = App::new();
	let result = app.run(terminal);
	restore();
	result
}
#[derive(Debug, Default, EnumCycle, PartialEq)]
enum Window {
	#[default]
	Log,
	Menu,
	Inventory,
}
#[derive(Debug, Default)]
pub struct App {
	window: Window,
	current: u8,
	selected: bool,
	exit: bool,
}
impl App {
	fn new() -> App {
		Self {
			window: Window::default(),
			current: 0u8,
			selected: false,
			exit: false,
		}
	}
	pub fn run(&mut self, mut terminal: DefaultTerminal) -> Result<()> {
		while !self.exit {
			terminal.draw(|frame| self.render(frame))?;
			self.handle_events()?;
		}
		Ok(())
	}
	fn render(&self, frame: &mut Frame) {
		let layout = Layout::default()
			.direction(Horizontal)
			.margin(1)
			.constraints(vec![Fill(1), Fill(4)])
			.split(frame.area());
		let left = Layout::default()
			.direction(Vertical)
			.constraints(vec![Fill(1), Fill(4)])
			.split(layout[0]);
		fn block<'a>() -> Block<'a> {
			Block::new().borders(Borders::ALL)
		}
		let mut inv_arr = vec![];
		for (i, n) in ["Add Items", "Drop Items", "Open Inventory"]
			.iter()
			.enumerate()
		{
			inv_arr.push(ListItem::new(format!(
				"{} {}",
				if usize::from(self.current) == i {
					">"
				} else {
					" "
				},
				*n
			)));
		}
		let style = Style::default();
		let title_style = style.add_modifier(Modifier::BOLD);
		frame.render_widget(
			List::new(inv_arr)
				.block(block().title("Inventory").title_style(
					if self.window == Window::Inventory {
						title_style.add_modifier(Modifier::UNDERLINED)
					} else {
						title_style
					},
				))
				.style(style.fg(Color::Red)),
			left[0],
		);
		frame.render_widget(
			block()
				.title("Menu")
				.title_style(if self.window == Window::Menu {
					title_style.add_modifier(Modifier::UNDERLINED)
				} else {
					title_style
				})
				.style(style.fg(Color::Green)),
			left[1],
		);
		frame.render_widget(
			block()
				.title("Log")
				.title_style(if self.window == Window::Log {
					title_style.add_modifier(Modifier::UNDERLINED)
				} else {
					title_style
				})
				.style(style.fg(Color::Blue)),
			layout[1],
		);
	}
	fn handle_events(&mut self) -> Result<()> {
		match read()? {
			Event::Key(key_event) if key_event.kind == KeyEventKind::Press => {
				self.handle_key_event(key_event)
			}
			_ => {}
		};
		Ok(())
	}
	fn handle_key_event(&mut self, key_event: KeyEvent) {
		match key_event.code {
			KeyCode::Char('q') | KeyCode::Esc => self.exit(),
			KeyCode::Up => match self.window {
				Window::Log => {}
				Window::Menu => {}
				Window::Inventory => self.current = self.current.saturating_sub(1),
			},
			KeyCode::Down => match self.window {
				Window::Log => {}
				Window::Menu => {}
				Window::Inventory => self.current = self.current.saturating_add(1),
			},
			KeyCode::Char(' ') | KeyCode::Enter => self.selected = !self.selected,
			KeyCode::Tab => self.window = self.window.down(),
			_ => {}
		}
	}
	fn exit(&mut self) {
		self.exit = true;
	}
}

use {
	crate::app::{
		methods::{
			exit::exit,
			handle_events::main as handle_events,
			new::new,
			render::render,
			run::run,
		},
		window::Window,
	},
	color_eyre::Result,
	ratatui::{
		DefaultTerminal,
		Frame,
		widgets::ListState,
	},
};
mod methods;
mod window;
#[derive(Debug, Default, Clone)]
pub struct Item {
	name: String,
	count: u8,
}
#[derive(Debug, Default, Clone)]
struct State {
	inventory: Vec<Item>,
	available_items: Vec<(String, u8)>,
	logs: Vec<String>,
	log_state: ListState,
}
#[derive(Debug, Default, Clone)]
pub struct App {
	window: Window,
	current: u8,
	selected: (bool, u8),
	exit: bool,
	state: State,
}
impl App {
	pub fn new() -> App {
		new()
	}
	pub fn run(&mut self, terminal: DefaultTerminal) -> Result<()> {
		run(self, terminal)
	}
	fn render(&self, frame: &mut Frame) {
		render(self, frame)
	}
	fn handle_events(&mut self) -> Result<()> {
		handle_events(self)
	}
	fn exit(&mut self) {
		exit(self)
	}
}

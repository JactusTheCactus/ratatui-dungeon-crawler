use {
	crate::app::{
		App,
		State,
		window::Window,
	},
	ratatui::widgets::ListState,
};
pub fn new() -> App {
	App {
		window: Window::default(),
		current: 0,
		selected: (false, 0),
		exit: false,
		state: State {
			inventory: vec![],
			available_items: vec![
				("Sword".into(), 1),
				("Shield".into(), 1),
				("Bow".into(), 1),
				("Arrow".into(), 50),
			],
			logs: vec![],
			log_state: ListState::default(),
		},
	}
}

use {
	crate::app::{
		App,
		methods::render::{
			block::block,
			inv::inv,
			log::log,
			menu::menu,
			new::new,
		},
	},
	ratatui::{
		Frame,
		layout::{
			Constraint::Fill,
			Direction::{
				Horizontal,
				Vertical,
			},
			Layout,
			Rect,
		},
		style::Style,
	},
};
mod block;
mod inv;
mod log;
mod menu;
mod new;
pub struct Render {
	app: App,
	style: Style,
	title_style: Style,
}
impl Render {
	fn new(app: &App, style: Style) -> Self {
		new(app, style)
	}
	fn inv(&mut self, frame: &mut Frame, area: Rect) {
		inv(self, frame, area);
	}
	fn menu(&mut self, frame: &mut Frame, area: Rect) {
		menu(self, frame, area);
	}
	fn log(&mut self, frame: &mut Frame, area: Rect) {
		log(self, frame, area);
	}
}
pub fn render(app: &App, frame: &mut Frame) {
	let layout = Layout::default()
		.direction(Horizontal)
		.margin(1)
		.constraints([Fill(1), Fill(4)])
		.split(frame.area());
	let left = Layout::default()
		.direction(Vertical)
		.constraints([Fill(1), Fill(4)])
		.split(layout[0]);
	let mut render = Render::new(app, Style::default());
	render.inv(frame, left[0]);
	render.menu(frame, left[1]);
	render.log(frame, layout[1]);
}

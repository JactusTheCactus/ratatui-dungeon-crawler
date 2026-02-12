use {
	crate::app::{
		methods::render::{
			Render,
			block::block,
		},
		window::Window,
	},
	ratatui::{
		Frame,
		layout::Rect,
		style::{
			Color,
			Modifier,
		},
		widgets::List,
	},
};
pub fn log(this: &mut Render, frame: &mut Frame, area: Rect) {
	let list = List::new(this.app.state.logs.clone());
	frame.render_stateful_widget(
		list.block(
			block()
				.title("Log")
				.title_style(if this.app.window == Window::Log {
					this.title_style.add_modifier(Modifier::UNDERLINED)
				} else {
					this.title_style
				}),
		)
		.style(this.style.fg(Color::Blue)),
		area,
		&mut this.app.state.log_state,
	);
}

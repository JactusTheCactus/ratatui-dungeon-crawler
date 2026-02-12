use {
	crate::app::{
		App,
		methods::render::Render,
	},
	ratatui::style::{
		Modifier,
		Style,
	},
};
pub fn new(app: &App, style: Style) -> Render {
	Render {
		app: app.clone(),
		style,
		title_style: style.add_modifier(Modifier::BOLD),
	}
}

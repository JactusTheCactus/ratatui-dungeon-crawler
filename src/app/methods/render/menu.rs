use {
	crate::app::{
		Item,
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
pub fn menu(this: &mut Render, frame: &mut Frame, area: Rect) {
	frame.render_widget(
		block()
			.title("Menu")
			.title_style(if this.app.window == Window::Menu {
				this.title_style.add_modifier(Modifier::UNDERLINED)
			} else {
				this.title_style
			})
			.style(this.style.fg(Color::Green)),
		area,
	);
	frame.render_widget(
		match this.app.selected.1 {
			0 => {
				let mut vec = vec![];
				for Item { name, count } in &this.app.state.inventory {
					vec.push(format!("{name}×{count}"));
				}
				List::new(vec)
			}
			1 => {
				let mut vec = vec![];
				for (i, (name, count)) in this.app.state.available_items.iter().enumerate() {
					vec.push(format!(
						"{} {name}×{count}",
						if usize::from(this.app.current) == i && this.app.window == Window::Menu {
							'>'
						} else {
							' '
						},
					));
				}
				List::new(vec)
			}
			// 2 => Paragraph::new("Drop Items"),
			_ => List::default(),
		},
		block().inner(area),
	);
}

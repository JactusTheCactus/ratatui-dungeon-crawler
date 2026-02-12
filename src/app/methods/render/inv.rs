use {
	crate::app::{
		methods::render::{
			Render,
			block,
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
		widgets::{
			List,
			ListItem,
		},
	},
};
pub fn inv(this: &mut Render, frame: &mut Frame, area: Rect) {
	let mut inv_vec = vec![];
	for (i, n) in ["Open Inventory", "Add Items", "Drop Items"]
		.iter()
		.enumerate()
	{
		let selected = usize::from(this.app.selected.1) == i;
		inv_vec.push(ListItem::new(format!(
			"{} {}{}{}",
			if usize::from(this.app.current) == i && this.app.window == Window::Inventory {
				'>'
			} else {
				' '
			},
			if selected { '[' } else { ' ' },
			*n,
			if selected { ']' } else { ' ' },
		)));
	}
	frame.render_widget(
		List::new(inv_vec)
			.block(block().title("Inventory").title_style(
				if this.app.window == Window::Inventory {
					this.title_style.add_modifier(Modifier::UNDERLINED)
				} else {
					this.title_style
				},
			))
			.style(this.style.fg(Color::Red)),
		area,
	);
}

use {
	crate::app::{
		App,
		Item,
		window::Window,
	},
	color_eyre::Result,
	crossterm::event::{
		Event,
		KeyCode,
		KeyEventKind,
		read,
	},
	enum_cycling::EnumCycle,
};
pub fn main(app: &mut App) -> Result<()> {
	match read()? {
		Event::Key(key_event) if key_event.kind == KeyEventKind::Press => match key_event.code {
			KeyCode::Char('q') | KeyCode::Esc => app.exit(),
			KeyCode::Up | KeyCode::Char('w') | KeyCode::Char('k') => {
				app.current = app.current.saturating_sub(1)
			}
			KeyCode::Down | KeyCode::Char('s') | KeyCode::Char('j') => {
				app.current = app.current.saturating_add(1)
			}
			KeyCode::Char(' ') | KeyCode::Enter => match app.window {
				Window::Inventory => {
					if app.current == app.selected.1 {
						app.selected.0 = !app.selected.0;
					} else {
						app.selected.0 = false;
					}
					if app.selected.0 {
						app.selected.1 = u8::MAX
					} else {
						app.selected.1 = app.current;
					}
				}
				Window::Menu => {
					if let Some((name, count)) =
						app.state.available_items.get(usize::from(app.current))
					{
						app.state.inventory.push(Item {
							name: name.into(),
							count: *count,
						});
						app.state
							.logs
							.push(format!("Added {name}×{count} to inventory"));
						app.state.log_state.select(Some(app.state.logs.len() - 1));
					}
				}
				Window::Log => {}
			},
			KeyCode::Tab => app.window = app.window.down(),
			_ => {}
		},
		_ => {}
	};
	Ok(())
}

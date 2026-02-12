use {
	crate::app::App,
	color_eyre::Result,
	ratatui::DefaultTerminal,
};
pub fn run(app: &mut App, mut terminal: DefaultTerminal) -> Result<()> {
	while !app.exit {
		terminal.draw(|frame| app.render(frame))?;
		app.handle_events()?;
	}
	Ok(())
}

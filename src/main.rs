use {
	color_eyre::{
		Result,
		install,
	},
	ratatui::{
		init,
		restore,
	},
	ratatui_dungeon_crawler::app::App,
};
fn main() -> Result<()> {
	install()?;
	let result = App::new().run(init());
	restore();
	result
}

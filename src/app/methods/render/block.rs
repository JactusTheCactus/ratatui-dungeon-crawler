use ratatui::widgets::{
	Block,
	BorderType,
	Borders,
};
pub fn block<'a>() -> Block<'a> {
	Block::new()
		.borders(Borders::ALL)
		.border_type(BorderType::Thick)
}

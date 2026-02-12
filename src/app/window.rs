use enum_cycling_derive::EnumCycle;
#[derive(Debug, Default, EnumCycle, PartialEq, Clone)]
pub enum Window {
	#[default]
	Log,
	Menu,
	Inventory,
}

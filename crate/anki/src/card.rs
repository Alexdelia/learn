use crate::flag::Flag;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CardInfo {
	pub card_id: u64,
	pub due: i64,
	pub flag: Option<Flag>,
	pub interval: i64,
	pub lapses: u32,
	pub new: bool,
	pub note_id: u64,
	pub ord: u32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Review {
	pub ease: i64,
	pub interval: i64,
	pub time_ms: i64,
}

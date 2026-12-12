#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PieceKind {
	Added,
	Removed,
	Same,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Piece {
	pub kind: PieceKind,
	pub text: String,
}

use core::mem::take;

use crate::piece::{Piece, PieceKind};

#[derive(Default)]
pub(crate) struct PieceBuilder {
	added: String,
	piece_list: Vec<Piece>,
	removed: String,
	same: String,
}

impl PieceBuilder {
	pub(crate) fn finish(mut self) -> Vec<Piece> {
		self.flush_same();
		self.flush_edit();
		self.piece_list
	}

	fn flush_edit(&mut self) {
		flush(&mut self.piece_list, PieceKind::Removed, &mut self.removed);
		flush(&mut self.piece_list, PieceKind::Added, &mut self.added);
	}

	fn flush_same(&mut self) {
		flush(&mut self.piece_list, PieceKind::Same, &mut self.same);
	}

	pub(crate) fn push_added(&mut self, letter: char) {
		self.flush_same();
		self.added.push(letter);
	}

	pub(crate) fn push_removed(&mut self, letter: char) {
		self.flush_same();
		self.removed.push(letter);
	}

	pub(crate) fn push_same(&mut self, letter: char) {
		self.flush_edit();
		self.same.push(letter);
	}
}

fn flush(piece_list: &mut Vec<Piece>, kind: PieceKind, text: &mut String) {
	if !text.is_empty() {
		piece_list.push(Piece {
			kind,
			text: take(text),
		});
	}
}

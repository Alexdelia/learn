use judge::{Feedback, Item, Mark, Piece, PieceKind, Scale, Tick};

pub(crate) fn encode(feedback: &Feedback) -> String {
	let mut line_list: Vec<String> = Vec::new();
	for item in &feedback.item_list {
		push_item(&mut line_list, item);
	}
	if let Some(note) = feedback.note.as_ref() {
		line_list.push(format!("note\t{}", escape(note)));
	}
	if let Some(scale) = feedback.scale.as_ref() {
		push_scale(&mut line_list, scale);
	}
	line_list.join("\n")
}

fn push_item(line_list: &mut Vec<String>, item: &Item) {
	let right = item.right.as_deref().map_or_else(String::new, escape);
	line_list.push(format!("item\t{}\t{right}", mark_word(item.mark)));
	line_list.extend(item.piece_list.iter().map(piece_line));
}

fn piece_line(piece: &Piece) -> String {
	format!("piece\t{}\t{}", piece_word(piece.kind), escape(&piece.text))
}

fn push_scale(line_list: &mut Vec<String>, scale: &Scale) {
	line_list.push(format!(
		"scale\t{}\t{}\t{}\t{}\t{}",
		scale.gap,
		escape(&scale.label),
		scale.close_limit,
		scale.wrong_limit,
		scale.range
	));
	line_list.extend(scale.tick_list.iter().map(tick_line));
}

fn tick_line(tick: &Tick) -> String {
	format!("tick\t{}\t{}", tick.value, escape(&tick.label))
}

const fn mark_word(mark: Mark) -> &'static str {
	match mark {
		Mark::Close => "close",
		Mark::Missing => "missing",
		Mark::Right => "right",
		Mark::Variant => "variant",
		Mark::Wrong => "wrong",
	}
}

const fn piece_word(kind: PieceKind) -> &'static str {
	match kind {
		PieceKind::Added => "added",
		PieceKind::Removed => "removed",
		PieceKind::Same => "same",
	}
}

fn escape(text: &str) -> String {
	text.replace('\\', "\\\\")
		.replace('\t', "\\t")
		.replace('\n', "\\n")
}

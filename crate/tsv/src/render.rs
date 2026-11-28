use crate::error::Error;

pub fn render(header: &[&str], row_list: &[Vec<String>]) -> Result<String, Error> {
	let mut text = header.join("\t");
	text.push('\n');
	for (index, row) in row_list.iter().enumerate() {
		check_row(index, row)?;
		text.push_str(&row.join("\t"));
		text.push('\n');
	}
	Ok(text)
}

fn check_row(index: usize, row: &[String]) -> Result<(), Error> {
	row.iter()
		.position(|cell| cell.contains(['\t', '\n']))
		.map_or(Ok(()), |column| {
			Err(Error::Cell {
				column: column.saturating_add(1),
				row: index.saturating_add(1),
			})
		})
}

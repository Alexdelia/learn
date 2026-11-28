use crate::error::Error;

pub fn parse(text: &str, header: &[&str]) -> Result<Vec<Vec<String>>, Error> {
	let mut line_list = text.lines();
	let found = line_list.next().unwrap_or_default();
	if found != header.join("\t") {
		return Err(Error::Header {
			found: found.to_owned(),
		});
	}
	line_list
		.enumerate()
		.map(|(index, line)| parse_row(index.saturating_add(2), line, header.len()))
		.collect()
}

fn parse_row(line_number: usize, line: &str, expected: usize) -> Result<Vec<String>, Error> {
	let cell_list: Vec<String> = line.split('\t').map(str::to_owned).collect();
	if cell_list.len() == expected {
		Ok(cell_list)
	} else {
		Err(Error::CellCount {
			expected,
			found: cell_list.len(),
			line: line_number,
		})
	}
}

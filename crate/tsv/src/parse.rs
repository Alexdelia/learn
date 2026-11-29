use crate::error::Error;
use crate::row::Row;

pub fn parse(text: &str, header: &[&str]) -> Result<Vec<Row>, Error> {
	let mut line_list = text.lines();
	let found = line_list.next().unwrap_or_default();
	if found != header.join("\t") {
		return Err(Error::Header {
			found: found.to_owned(),
		});
	}
	line_list
		.enumerate()
		.map(|(index, line)| parse_row(index.saturating_add(2), line, header))
		.collect()
}

fn parse_row(line_number: usize, line: &str, header: &[&str]) -> Result<Row, Error> {
	let cell_list: Vec<String> = line.split('\t').map(str::to_owned).collect();
	if cell_list.len() == header.len() {
		Ok(Row::new(header, cell_list, line_number))
	} else {
		Err(Error::CellCount {
			expected: header.len(),
			found: cell_list.len(),
			line: line_number,
		})
	}
}

use core::fmt;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Error {
	Cell {
		column: usize,
		row: usize,
	},
	CellCount {
		expected: usize,
		found: usize,
		line: usize,
	},
	Header {
		found: String,
	},
}

impl fmt::Display for Error {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		match self.clone() {
			Self::Cell { column, row } => {
				write!(f, "row {row} column {column}: cell holds a tab or newline")
			}
			Self::CellCount {
				expected,
				found,
				line,
			} => {
				write!(f, "line {line}: {found} cells, expected {expected}")
			}
			Self::Header { found } => write!(f, "wrong header: {found}"),
		}
	}
}

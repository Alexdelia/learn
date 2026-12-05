#[derive(Clone, Debug, PartialEq)]
pub enum FsrsFit {
	Changed(Vec<f64>),
	Declined,
	Unchanged,
}

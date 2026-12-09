use core::ops::Sub as _;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Bound {
	pub max: (f64, f64),
	pub min: (f64, f64),
}

impl Bound {
	pub(crate) const fn centre(self) -> (f64, f64) {
		(
			f64::midpoint(self.min.0, self.max.0),
			f64::midpoint(self.min.1, self.max.1),
		)
	}

	pub(crate) fn height(self) -> f64 {
		self.max.1.sub(self.min.1)
	}

	pub(crate) fn of(ring_list: &[Vec<(f64, f64)>]) -> Option<Self> {
		ring_list
			.iter()
			.flatten()
			.map(|&point| Self {
				max: point,
				min: point,
			})
			.reduce(Self::union)
	}

	const fn union(self, other: Self) -> Self {
		Self {
			max: (self.max.0.max(other.max.0), self.max.1.max(other.max.1)),
			min: (self.min.0.min(other.min.0), self.min.1.min(other.min.1)),
		}
	}

	pub(crate) fn width(self) -> f64 {
		self.max.0.sub(self.min.0)
	}
}

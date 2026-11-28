use jiff::Span;
use jiff::civil::Date;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Period {
	pub first: Date,
	pub last: Date,
}

#[must_use]
pub fn last_twelve_months(today: Date) -> Period {
	let this_month = today.first_of_month();
	Period {
		first: this_month.saturating_sub(Span::new().months(12)),
		last: this_month.saturating_sub(Span::new().days(1)),
	}
}

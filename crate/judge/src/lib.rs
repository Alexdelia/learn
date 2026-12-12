mod count;
#[cfg(test)]
mod count_test;
mod edit_table;
mod exact_verdict;
#[cfg(test)]
mod exact_verdict_test;
mod fold;
#[cfg(test)]
mod fold_test;
mod letter_diff;
#[cfg(test)]
mod letter_diff_test;
mod letter_unit;
mod list_verdict;
#[cfg(test)]
mod list_verdict_test;
mod name_verdict;
#[cfg(test)]
mod name_verdict_test;
mod number_verdict;
#[cfg(test)]
mod number_verdict_test;
mod piece;
mod piece_builder;
mod short_number;
#[cfg(test)]
mod short_number_test;
mod typo;
#[cfg(test)]
mod typo_test;
mod verdict;
#[cfg(test)]
mod verdict_test;

pub use count::parse_count;
pub use exact_verdict::judge_exact;
pub use letter_diff::letter_diff;
pub use list_verdict::judge_list;
pub use name_verdict::judge_name;
pub use number_verdict::judge_number;
pub use piece::{Piece, PieceKind};
pub use short_number::short_number;
pub use verdict::{Color, Verdict};

#[cfg(test)]
mod card_test;
mod collection_impl;
#[cfg(test)]
mod failure_test;
mod fake;
#[cfg(test)]
mod fake_test;
#[cfg(test)]
mod fsrs_test;
#[cfg(test)]
mod media_test;
#[cfg(test)]
mod model_test;
#[cfg(test)]
mod note_test;
#[cfg(test)]
mod review_test;
#[cfg(test)]
mod setting_test;
#[cfg(test)]
mod sync_test;
#[cfg(test)]
mod test_support;

pub use self::fake::FakeCollection;

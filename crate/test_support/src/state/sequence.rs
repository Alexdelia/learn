use crate::state::State;

pub(super) const fn next_id(state: &mut State) -> u64 {
	state.next_id = state.next_id.saturating_add(1);
	state.next_id
}

pub(super) const fn tick(state: &mut State) -> i64 {
	state.clock = state.clock.saturating_add(1);
	state.clock
}

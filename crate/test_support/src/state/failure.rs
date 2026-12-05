use anki::Error;

use crate::state::State;

pub(crate) fn check_failure(state: &mut State, action: &str) -> Result<(), Error> {
	if let Some(failure) = state.failure.as_mut()
		&& failure.0 == action
	{
		if failure.1 == 0 {
			return Err(Error::Anki(format!(
				"fake collection: forced failure of {action}"
			)));
		}
		failure.1 = failure.1.saturating_sub(1);
	}
	Ok(())
}

pub(crate) fn count_toward_bridge_down(state: &mut State, action: &str) {
	if let Some(trigger) = state.bridge_down_after.as_mut()
		&& trigger.0 == action
	{
		if trigger.1 == 0 {
			state.bridge_down = true;
			state.bridge_down_after = None;
		} else {
			trigger.1 = trigger.1.saturating_sub(1);
		}
	}
}

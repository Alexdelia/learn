pub(crate) const OPTIMIZE_ABOUT: &str = "Fit FSRS to your reviews now";

pub(crate) const OPTIMIZE_LONG_ABOUT: &str = "\
Fit FSRS to your reviews now: the same step `learn sync` runs on its own
every optimize_every_days days (anki/learn.toml, default 30) when FSRS is on.
This command runs it whatever the FSRS switch and the last fit date.

It needs each subject folder and anki/ committed, like `learn sync`, and
stops before any Anki call while a conflict marker remains in anki/, or
while weight in an anki/deck/<subject>/fsrs.toml differs from
anki/synced.toml (an edit not yet synced: run `learn sync` first). It syncs
with AnkiWeb, fits the FSRS parameters of each learn::<subject> preset on
its reviews, then syncs again.

Report:
  - \"FSRS optimized\": the new weights are in Anki,
    anki/deck/<subject>/fsrs.toml (key weight) and anki/synced.toml.
    Commit both, then sync Anki desktop and AnkiDroid.
  - \"FSRS optimized: weights unchanged\": the fit kept the weights.
  - \"FSRS optimize skipped: too few reviews\": Anki declined the fit; the
    weights stay.
  - \"learn::<subject> moved back to its own preset from <preset>\": the
    deck was switched to another preset in Anki; it is back on its own.
  Every outcome records the date in anki/synced.toml (commit it): the next
  automatic fit by `learn sync` comes optimize_every_days days later.";

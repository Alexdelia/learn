pub(crate) const SYNC_ABOUT: &str = "Sync chemistry/ with Anki, both ways";

pub(crate) const SYNC_LONG_ABOUT: &str = "\
Sync chemistry/ with Anki, both ways: item content, progress, mastered and
new-card order.

First-time setup:
  1. Create a free AnkiWeb account at https://ankiweb.net
  2. Start Anki from the dev shell with `anki`, log in to AnkiWeb in Anki,
     and sync. The first sync uploads the collection.
  3. Install AnkiDroid on the phone, log in to AnkiWeb, and sync.
     The first sync downloads the collection.
  Details: https://docs.ankiweb.net/syncing.html

Every run:
  - Sync AnkiDroid first. A phone edit or review not yet on AnkiWeb can be
    lost when the desktop pushes the same note or moves new cards.
  - Anki must be open, and chemistry/ must be committed: sync refuses
    uncommitted changes because it overwrites item files when it pulls an
    Anki edit.

Mastered:
  - In the repo, add `mastered = 2026-11-29` (a bare date, above the first
    [table]) to chemistry/<id>/progress.toml; sync tags the note `mastered`.
  - On the phone, tag the card `mastered`; sync writes the date in the repo.
  - To unmaster, delete the date in progress.toml; sync removes the tag.
    Removing the tag only on the phone does not unmaster: sync adds it back.

New cards per day is a deck option in Anki (default 20), not set by sync.";

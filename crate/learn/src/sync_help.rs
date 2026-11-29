pub(crate) const SYNC_ABOUT: &str = "Sync chemistry/ with Anki, both ways";

pub(crate) const SYNC_LONG_ABOUT: &str = "\
Sync chemistry/ with Anki, both ways: item content, progress, mastered and
new-card order.

First-time setup:
  1. Create a free AnkiWeb account at https://ankiweb.net
  2. Start Anki from the dev shell with `anki`, log in to AnkiWeb in Anki,
     and sync by hand once, before the first `learn sync`. When Anki asks
     Upload or Download: Upload keeps this desktop and overwrites AnkiWeb,
     Download keeps AnkiWeb and overwrites this desktop.
     On a new or empty AnkiWeb account, choose Upload.
  3. Install AnkiDroid on the phone, log in to AnkiWeb, and sync.
     The first sync downloads the collection.
  4. After the first `learn sync`, open the learn::chemistry deck options
     in Anki and turn on \"Bury new siblings\" and \"Bury review siblings\",
     so the cards of one item do not come the same day.
  Details: https://docs.ankiweb.net/syncing.html

Every run:
  - Sync AnkiDroid first. A phone edit or review not yet on AnkiWeb can be
    lost when the desktop pushes the same note or moves new cards.
  - Anki must be open, and chemistry/ must be committed: sync refuses
    uncommitted changes because it overwrites item files when it pulls an
    Anki edit.

After a run:
  - Review `git diff chemistry/`: a pulled item shows Anki's text. To keep
    the repo text, revert that hunk only, and always commit `sync.tsv` as
    written: the next run pushes the kept text.

Mastered:
  - In the repo, add `mastered = 2026-11-29` (a bare date, above the first
    [table]) to chemistry/<id>/progress.toml; sync tags the note `mastered`.
  - On the phone, tag the card `mastered`; sync writes the date in the repo.
  - To unmaster, delete the date in progress.toml; sync removes the tag.
    Removing the tag only on the phone does not unmaster: sync adds it back.

New cards per day is a deck option in Anki (default 20), not set by sync.";

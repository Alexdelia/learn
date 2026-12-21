pub(crate) const SYNC_ABOUT: &str = "Sync each subject folder and anki/ with Anki, both ways";

pub(crate) const SYNC_LONG_ABOUT: &str = "\
Sync each subject folder and anki/ with Anki, both ways: item content,
progress, mastered, flags, new-card order and Anki settings. Sync keeps its
own Anki collection in $XDG_DATA_HOME/learn/collection.anki2 (default
~/.local/share/learn/) and syncs it with AnkiWeb: Anki desktop does not need
to be open.

First-time setup:
  1. Create a free AnkiWeb account at https://ankiweb.net
  2. Run `learn login`: it asks the AnkiWeb username and password and keeps
     only the login key, never the password.
  3. Start Anki from the dev shell with `anki`, log in to AnkiWeb in Anki,
     and sync by hand once, before the first `learn sync`. When Anki asks
     Upload or Download: Upload keeps this desktop and overwrites AnkiWeb,
     Download keeps AnkiWeb and overwrites this desktop.
     On a new or empty AnkiWeb account, choose Upload.
  4. Install AnkiDroid on the phone, log in to AnkiWeb, and sync.
     The first sync downloads the collection.
  5. The first `learn sync` gets the collection from AnkiWeb and writes
     anki/ from Anki's settings: commit it (see Settings).
  Details: https://docs.ankiweb.net/syncing.html

Every run:
  - Sync AnkiDroid and Anki desktop first (desktop syncs when closed). An
    edit or review not yet on AnkiWeb can be lost when sync pushes the same
    note or moves new cards.
  - Each subject folder and anki/ must be committed: sync refuses uncommitted
    changes because it overwrites item and setting files when it pulls an Anki
    edit, and deletes items when their note is deleted in Anki.

After a run:
  - Review `git diff` of each subject folder: a pulled item shows Anki's
    text. To keep the repo text, revert that hunk only, and always
    commit `sync.tsv` as written: the next run pushes the kept text.
  - Sync AnkiDroid and Anki desktop to get the run's changes.

Settings:
  - anki/ holds the settings AnkiWeb syncs, in files named after Anki's
    screens: anki/collection/<section>.toml (Preferences),
    anki/deck/learn/<section>.toml (the options preset of the parent deck
    learn) and anki/deck/<subject>/<section>.toml (the options preset of
    learn::<subject>: learn::chemistry, learn::geography).
    anki/synced.toml is the state at the last sync: commit it as written,
    never edit it.
  - anki/collection/onigiri.toml holds the collection keys of the Onigiri
    add-on (theme colors, layout, screen state); its study records (pomodoro
    sessions, tasks, notes, prep plans, display name) stay out.
  - anki/desktop/onigiri.toml holds the Onigiri settings file of the Anki
    profile named by desktop_profile = \"<name>\" in anki/learn.toml (same
    profile name on every host); without it the file is skipped and
    reported. Host-local keys (window and sidebar state, Onigiri's own
    AnkiWeb sync) stay out. Deleting a key resets it to Onigiri's default.
    Always close Anki desktop before `learn sync`: while it runs, the file
    is skipped and reported.
  - A key a TOML file cannot hold (a null inside a list or table, a name
    that is not a bare key) is left as is on both sides for that run and
    reported as \"setting skipped <section> <key>: <reason>\".
  - First run: sync writes anki/ from Anki's values, changes no setting in
    Anki and reports \"settings written to anki/ from Anki\". With FSRS
    already on in Anki, it may also fit the weights (see FSRS optimize).
  - The parent deck learn and each learn::<subject> deck keep an options
    preset of their own, named after the deck. When switched away in Anki,
    it is moved back on the next run (`learn sync` or `learn optimize`),
    which reports \"learn moved back to its own preset from <preset>\" or
    \"learn::<subject> moved back to its own preset from <preset>\";
    <preset> is left unchanged.
  - A value changed in a file reaches Anki, a value changed in Anki reaches
    its file; the report says `setting pushed <section> <key>` or
    `setting pulled <section> <key>`. Deleting a key unsets that setting in
    Anki; if Anki cannot unset it, sync stops and names the key.
  - A key changed on both sides to different values is a conflict: sync
    writes <<<<<<< repo, =======, >>>>>>> anki around it in its file,
    changes nothing in Anki for that key, finishes the run and reports
    \"anki/<file>: conflict on <key>, resolve and commit\".
    To resolve: edit the file, keep one value, delete the 3 marker lines,
    commit and run sync again. While a marker remains, sync stops before
    it calls Anki or AnkiWeb: \"resolve the conflict in <file>\".
  - After a run, review `git diff anki/` like a subject folder and commit it.

Parent deck limits:
  - The parent limit caps the whole deck tree: the parent's new_per_day and
    review_per_day must each be at least the sum of the subject limits, for
    example 20 + 30 = 50 new and 200 + 300 = 500 reviews. When lower, sync
    stops before changing Anki and names the key and minimum to raise.
  - Raise the limit in anki/deck/learn/daily_limit.toml or learn deck options
    in Anki, then run sync again.

FSRS optimize:
  - When FSRS is on (anki/collection/scheduling.toml, fsrs = true), sync
    fits the FSRS weights of each learn::<subject> deck to your reviews
    every optimize_every_days days (anki/learn.toml, default 30; never sent
    to Anki). It writes them to Anki, anki/deck/<subject>/fsrs.toml (key
    weight) and anki/synced.toml, and reports \"FSRS optimized\": commit.
  - \"FSRS optimized: weights unchanged\": the fit kept the weights.
    \"FSRS optimize skipped: too few reviews\": Anki declined the fit; the
    weights stay. Either way anki/synced.toml records the date (commit it)
    and the next fit comes optimize_every_days days later.
  - A conflict in fsrs.toml skips the fit for that run.
  - `learn optimize` runs the fit now, whatever the switch and the date.

Leeches:
  - A card you keep failing becomes a leech: Anki tags its note `leech`
    and keeps it in your reviews. Every run reports
    \"<id> leech: rework its hook, picture or caption\".
  - Rework the item in <subject>/<id>/, sync, then remove the leech tag
    from the note in Anki: the line stops.

Typed answers, chemistry:
  - Every card asks the answer typed: the name on every card but the
    `name` and `number` cards, the symbol on the `name` card, the atomic
    number on the `number` card (exact digits). The name ignores accents,
    not case; the symbol is case-sensitive, so \"FE\" is wrong.
  - Show Answer compares each letter: green is right, red is wrong, grey
    is missing. Then grade yourself:
    - accepted variant (\"Aluminum\" for \"Aluminium\"):
      correct, Good or Hard by effort
    - case slip: Good
    - misspelling (\"yterbium\"): Again
    - wrong digit (\"62\" for \"26\"): Again
    - Hard means correct with effort, never wrong
  - To skip typing on any card, leave the box empty and press Show Answer:
    the usual 4 buttons follow.
  - Accepted spellings are name_variant in chemistry/<id>/item.toml, shown
    on the back as \"also accepted: ...\".

Typed answers, geography:
  - The flag and map cards ask the name typed, the capital card the
    capitals, the population card the number. Show Answer colours the
    answer: advice only, the grade stays yours. Case and accents never
    count. An empty answer is red \"no answer\".
  - Name: green for the official name; red otherwise, except orange
    \"variant, official is <name>\" for an accepted variant and orange
    \"close: <name>\" for 1 or 2 letters off (names of 5 letters or more).
  - Capitals: comma separated, any order. Green when each matches exactly
    and none is extra; red when none matches, exactly or 1 or 2 letters
    off; orange otherwise, listing \"missing:\", \"wrong:\" and \"close:\".
  - Population: 68M, 68.4 m, 68 400 000, 450k or 1.4B. Shows \"off +3%\":
    green within 15%, orange within 30%, red above; red \"unreadable\"
    when it is not a number.

Mastered:
  - In the repo, add `mastered = 2026-11-29` (a bare date, above the first
    [table]) to <subject>/<id>/progress.toml; sync tags the note `mastered`.
  - On the phone, tag the card `mastered`; sync writes the date in the repo.
  - To unmaster, delete the date in progress.toml; sync removes the tag.
    Removing the tag only on the phone does not unmaster: sync adds it back.

Flags:
  - A flag set on the phone (any color) shows up as `flag = \"red\"` in the
    card's [table] of <subject>/<id>/progress.toml, and every run reports
    \"<id> <card> flagged <color>\" while the card stays flagged.
  - Fix the card, delete the flag line and commit: the next sync clears the
    flag in Anki.
  - Adding or changing the flag line in progress.toml sets it in Anki.
  - Changed on both sides since the last sync: Anki's flag wins.
  - Sync the phone with AnkiWeb before and after `learn sync`: a card the
    phone changed meanwhile wins (Anki keeps the newer card), so a cleared
    flag can come back and a new flag can be lost.

Notes added in Anki:
  - A learn-geography note added in Anki with an id not in the repo
    becomes a todo entry: sync writes geography/<id>/item.toml with the
    note's id and name (official), kind country and tag todo, and
    reports
    \"<id> added from Anki: finish the todo entry in the repo, then learn check\".
    The note's other fields are not kept: the next sync pushes the
    placeholder entry over them, so finish the entry in the repo.
  - A learn-chemistry note added in Anki or AnkiDroid with an id not in
    the repo becomes an item: sync writes chemistry/<id>/item.toml from its
    fields, each picture as picture-<slot>.<ext>, a row in index.tsv and
    one in sync.tsv, and reports \"<id> added from Anki\".
  - The id style is the subject's own: kebab-case for chemistry (zinc,
    rare-earth), snake_case for geography (new_caledonia). No folder of that
    name, in any case, may exist; otherwise the note is left alone and
    reported as \"<id> not added: <reason>\".
  - Anki knows no sources, picture license, source or author, nor the
    wikipedia title: sync writes them empty, so the next run stops on that
    item until you add sources in item.toml and the wikipedia title in
    index.tsv, and fill every empty picture field (caption, license,
    source, author) or replace the picture with `learn image`. Then run
    `learn rank`, commit.
  - A failed run can leave <subject>/<id>/ without item.toml: delete that
    folder, then sync again.
  - From then on it is an ordinary item.

Deleting an item:
  - Remove the item in the repo and commit: sync deletes its note in Anki
    and reports \"deleted in Anki <id>\".
  - Delete the note in Anki or on the phone: sync deletes the item folder
    and its rows in index.tsv, rank.tsv or order.tsv, and reports
    \"deleted in repo <id>\". The tree is left changed, like after a pull:
    review it and commit. Git keeps the old item. A delete wins over an
    edit on the other side.
  - To keep an item sync deleted in the repo: restore its folder and its
    index.tsv, rank.tsv or order.tsv rows, but commit sync.tsv as written.
    The next sync creates a new note: the review history is lost.
    `git checkout .` restores the sync.tsv row too, and the next sync
    deletes the item again.
  - An id field edited in Anki (Zinc, a trailing space) makes the note look
    unknown and the item deleted: sync stops before any change with
    note id \"<raw>\" looks like item <id>. Fix the id field in Anki.
  - If every note of a subject recorded in sync.tsv is missing in Anki,
    sync stops before any change with
    \"every <subject> note is missing in Anki\" (wrong collection or
    deleted note type).
  - To delete a whole subject: delete its items in the repo and commit; sync
    deletes the notes in Anki. Or in Anki first: delete its notes, then its
    items and <subject>/sync.tsv in the repo, and commit; with sync.tsv kept,
    sync stops on the missing notes.

Note type extended:
  When the repo appends a field or a card to the note type, `learn sync`
  adds it in place: the review history of the cards stays. In that run sync
  then does a one-way upload of its collection to AnkiWeb and reports
  \"note type changed: one-way upload done\".
  1. Before the run, sync AnkiDroid and Anki desktop first.
     A review not on AnkiWeb before the run is lost.
  2. After the run, sync Anki desktop and AnkiDroid and choose Download,
     never Upload.
  3. A run that fails after the change retries the upload on the next run;
     that retried upload also loses the reviews, edits and setting changes
     synced to AnkiWeb between the failed run and the retry.

Note type changed:
  Before changing the note type, run `learn sync` once, so Anki edits
  reach the repo: the rebuild below deletes the notes in Anki, and a sync
  after that stops with \"every <subject> note is missing in Anki\" until
  step 5.
  When sync stops with \"note type fields differ\" or \"note type card
  templates differ\", the repo changed a learn-<subject> note type by
  more than appending (a field or card removed, renamed or reordered).
  Rebuild it once; the review history of its cards is lost:
  1. Sync AnkiDroid, then leave it unused until step 7.
  2. Sync Anki desktop (or open it: it syncs on open), then
     Tools > Manage Note Types: delete learn-<subject>. Its notes and
     cards go with it. If the collection is now empty (no other notes),
     add one temporary note (Add, note type Basic): Anki offers only
     Download for an empty collection, and Download here would bring the
     old note type back.
  3. Sync Anki desktop by hand and choose Upload, never Download.
  4. Delete only $XDG_DATA_HOME/learn/collection.anki2 (default
     ~/.local/share/learn/), never collection.media or collection.media.db2:
     a media folder deleted without its db pushes media deletions to AnkiWeb.
  5. Delete <subject>/sync.tsv and commit that, and the note type change
     if not yet committed: sync refuses uncommitted changes, and with rows
     in sync.tsv but no note in Anki it stops with
     \"every <subject> note is missing in Anki\".
  6. Run `learn sync`: it downloads the collection again, creates the note
     type and every note except items tagged todo, and writes sync.tsv
     again: commit it.
  7. Sync Anki desktop. On AnkiDroid, sync and accept the download.
  8. Optional: Tools > Check Media in Anki desktop deletes unused pictures.
  9. If you added a temporary note, delete it in Anki desktop and sync.

Removing a picture:
  - After the sync that removes a picture, every run reports
    \"<id> picture <slot> removed\" until Tools > Empty Cards in Anki desktop
    deletes that picture's card and Anki desktop syncs. Do both before
    giving the slot a new subject, or the new picture inherits the old
    picture's reviews.";

# learn

Personal learning material and the tools that use it.

## Setup

- `direnv allow`: dev shell with every tool the repo uses
- `learn --help`: every command

## Anki desktop

`anki` from the dev shell starts Anki with the Onigiri and Deep Dive Stats
add-ons, themed with vity. Anki's own profiles stay where Anki keeps them.

Data root `$XDG_DATA_HOME/anki-nix/` (default `~/.local/share/anki-nix/`):

- `addon/`: rebuilt at every start from the Nix store; never edit it
- `user_files/<add-on>/`: add-on state, kept across starts
- `meta/<add-on>.json`: Onigiri and Deep Dive Stats add-on config and
  enable state, kept across starts
- `anki.pid`: the running Anki, read by `learn sync`

First time, on one host:

1. Set `desktop_profile = "<name>"` in `anki/learn.toml`: the Anki profile
   name, the same on every host. Without it `learn sync` skips the Onigiri
   settings file and says so.
2. Start `anki`, open Onigiri's Themes page and pick `Vity` (again after a
   vity change).
3. Close Anki (it syncs with AnkiWeb on close), run `learn sync`, commit
   `anki/`.

Every other host gets the theme on its next `learn sync`. Deep Dive Stats
gets vity from the second start of a profile: its settings file does not
exist before the first one.

Onigiri settings sync both ways through `learn sync`:

- `anki/collection/onigiri.toml`: Onigiri's collection keys (theme colors,
  layout, screen state); study records (pomodoro sessions, tasks, notes,
  prep plans, display name) stay out
- `anki/desktop/onigiri.toml`: Onigiri's settings file of the
  `desktop_profile` profile; host-local keys (window and sidebar state,
  Onigiri's own AnkiWeb sync) stay out
- deleting a key in either file resets it to Onigiri's default
- close desktop Anki before `learn sync`: while it runs, the settings file
  is skipped

Lost at the next start:

- add-ons installed from the Add-ons dialog
- Onigiri "Tools > Onigiri - Select version": Nix owns the version

Onigiri online features, none on without a user action under default
settings:

- announcements inbox (`script.google.com`): only when opened from the
  Onigiri menu
- reward code redeem (`script.google.com`): only when a code is entered
- Nook Rush recipes (`script.google.com`): off while Nook Level is off
  (`restaurant_level.enabled`, default false)
- Onigimon sprites (`raw.githubusercontent.com`): off while Onigimon is off
  (`onigimon.enabled`, default false)
- Select version (GitHub releases): only when opened from the menu, and
  unsupported here
- Onigiri's own AnkiWeb sync of its files (`ankiweb_sync_enabled`, default
  false): when on, `learn sync` skips the settings file

{ pkgs, source }:
let
  entry = package: installPrefix: meta: {
    name = baseNameOf installPrefix;
    path = "${package}/${installPrefix}";
    inherit meta;
  };
  persistent = package: entry package package.installPrefix "persistent";
  declared =
    name: config:
    entry (pkgs.ankiAddons.${name}.withConfig {
      inherit config;
    }) pkgs.ankiAddons.${name}.installPrefix "declared";
in
[
  (persistent (
    import ./onigiri.nix {
      inherit pkgs;
      input = source.onigiri;
    }
  ))
  (persistent (
    import ./deep-dive-stats.nix {
      inherit pkgs;
      input = source.deepDiveStats;
    }
  ))
  (declared "advanced-browser" {
    "Use a single list for fields" = false;
    "Show internal fields" = false;
    "Table content" = "No interaction";
    "Column alignment" = "Start";
  })
  (declared "fsrs4anki-helper" {
    easy_dates = [ ];
    days_to_reschedule = 7;
    auto_reschedule_after_sync = false;
    auto_disperse_after_sync = false;
    auto_disperse_when_review = false;
    auto_disperse_after_reschedule = false;
    mature_ivl = 21;
    reschedule_threshold = 0;
    debug_notify = false;
    fsrs_stats = true;
    display_memory_state = false;
    has_rated = false;
    show_steps_stats = false;
    show_true_retention = true;
    "reschedule-set-due-date" = false;
  })
]

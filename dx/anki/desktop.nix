{ pkgs }:
let
  ankiWithAddon = pkgs.anki.withAddons [
    pkgs.ankiAddons.review-heatmap
    (pkgs.ankiAddons.advanced-browser.withConfig {
      config = {
        "Use a single list for fields" = false;
        "Show internal fields" = false;
        "Table content" = "No interaction";
        "Column alignment" = "Start";
      };
    })
    (pkgs.ankiAddons.fsrs4anki-helper.withConfig {
      config = {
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
      };
    })
  ];
in
pkgs.writeShellScriptBin "anki" ''exec ${ankiWithAddon}/bin/anki "$@"''

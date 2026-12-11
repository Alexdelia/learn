mod adopt;
#[cfg(test)]
mod adopt_test;
mod area;
#[cfg(test)]
mod area_test;
mod badge;
#[cfg(test)]
mod badge_test;
mod capital;
mod capital_role;
#[cfg(test)]
mod capital_role_test;
#[cfg(test)]
mod capital_test;
mod capital_text;
#[cfg(test)]
mod capital_text_test;
mod card_order;
mod check;
#[cfg(test)]
mod check_test;
mod claim;
mod claim_state;
#[cfg(test)]
mod claim_state_test;
#[cfg(test)]
mod claim_test;
mod claim_text;
#[cfg(test)]
mod claim_text_test;
mod code;
mod code_cue;
#[cfg(test)]
mod code_cue_test;
#[cfg(test)]
mod code_test;
mod code_text;
#[cfg(test)]
mod code_text_test;
mod conflict;
#[cfg(test)]
mod conflict_test;
mod currency;
#[cfg(test)]
mod currency_test;
mod currency_text;
#[cfg(test)]
mod currency_text_test;
mod dated;
#[cfg(test)]
mod dated_test;
mod distinct;
#[cfg(test)]
mod distinct_test;
mod driving;
#[cfg(test)]
mod driving_test;
mod entry_seed;
#[cfg(test)]
mod entry_seed_test;
mod field;
#[cfg(test)]
mod field_test;
mod geography;
#[cfg(test)]
mod geography_test;
mod government;
#[cfg(test)]
mod government_test;
mod host_map;
#[cfg(test)]
mod host_map_test;
mod host_share;
#[cfg(test)]
mod host_share_test;
mod independence;
#[cfg(test)]
mod independence_test;
mod item;
mod item_problem;
#[cfg(test)]
mod item_problem_test;
#[cfg(test)]
mod item_test;
mod kind;
#[cfg(test)]
mod kind_test;
mod language;
#[cfg(test)]
mod language_test;
mod language_text;
#[cfg(test)]
mod language_text_test;
mod line_field;
mod load;
#[cfg(test)]
mod load_test;
mod model;
#[cfg(test)]
mod model_test;
mod movement_field;
mod movement_source_field;
mod movement_text;
#[cfg(test)]
mod movement_text_test;
mod name;
#[cfg(test)]
mod name_test;
mod order;
mod order_file;
#[cfg(test)]
mod order_file_test;
#[cfg(test)]
mod order_test;
mod outline;
mod outline_field;
mod outline_media;
#[cfg(test)]
mod outline_media_test;
mod picture_field;
mod picture_slot;
mod plain_kind;
mod population;
#[cfg(test)]
mod population_test;
mod profile_field;
mod pull;
#[cfg(test)]
mod pull_test;
mod rank_input;
#[cfg(test)]
mod rank_input_test;
#[cfg(test)]
mod real_item_test;
mod recognition_text;
#[cfg(test)]
mod recognition_text_test;
mod referendum;
#[cfg(test)]
mod referendum_test;
mod religion;
mod religion_group;
#[cfg(test)]
mod religion_group_test;
#[cfg(test)]
mod religion_test;
mod religion_text;
#[cfg(test)]
mod religion_text_test;
mod remove;
#[cfg(test)]
mod remove_test;
mod share;
#[cfg(test)]
mod share_test;
mod shared_capital;
mod source_field;
mod sparse_order;
#[cfg(test)]
mod sparse_order_test;
mod spoken_language;
mod status;
#[cfg(test)]
mod status_test;
mod status_text;
#[cfg(test)]
mod status_text_test;
mod tenth;
#[cfg(test)]
mod tenth_test;
mod tier;
#[cfg(test)]
mod tier_test;
mod validate;
mod validate_framing;
mod validate_language;
mod validate_movement;
mod validate_movement_label;
mod validate_plain;
mod validate_religion;
mod validate_slot;
#[cfg(test)]
mod validate_test;
mod validate_text;
mod warning;
#[cfg(test)]
mod warning_test;
mod world_rank;
#[cfg(test)]
mod world_rank_test;

pub use badge::badge;
pub use capital::Capital;
pub use capital_role::CapitalRole;
pub use check::{CheckReport, check_all};
pub use claim::{Claim, ClaimScope};
pub use claim_state::ClaimState;
pub use code::Code;
pub use conflict::Conflict;
pub use currency::Currency;
pub use dated::Dated;
pub use driving::Driving;
pub use entry_seed::entry_seed;
pub use field::{field_list, field_map};
pub use geography::Geography;
pub use government::Government;
pub use host_share::HostShare;
pub use independence::Independence;
pub use item::{Item, parse_item};
pub use kind::Kind;
pub use language::Language;
pub use name::Name;
pub use outline::Outline;
pub use picture_slot::{FLAG_SLOT, MAP_SLOT, MEMORABLE_SLOT_LIST};
pub use rank_input::{RankInput, rank_input};
pub use referendum::Referendum;
pub use religion::Religion;
pub use religion_group::ReligionGroup;
pub use share::Share;
pub use spoken_language::SpokenLanguage;
pub use status::{Recognition, UnStatus};
pub use tenth::Tenth;
pub use validate::{Problem, validate};
pub use warning::{SMALL_AREA_KM2, Warning, warning_list};
pub use world_rank::WorldRank;

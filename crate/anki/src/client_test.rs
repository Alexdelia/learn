extern crate alloc;

use alloc::collections::BTreeMap;

use serde_json::Value;

use crate::account::Account as _;
use crate::client::Client;
use crate::collection::Collection as _;
use crate::error::Error;
use crate::flag::Flag;
use crate::fsrs_fit::FsrsFit;
use crate::model::{Model, Template};
use crate::note::NewNote;
use crate::setting::{MovedBack, SettingMap, SettingRead};
use crate::test_support::FakeChannel;

fn parse(text: &str) -> Value {
	serde_json::from_str(text).unwrap()
}

fn fake_reply(result: &Value) -> FakeChannel {
	let fake = FakeChannel::new();
	fake.reply(Ok(format!(r#"{{"result":{result},"error":null}}"#)));
	fake
}

fn sent(fake: &FakeChannel) -> Value {
	let request_list = fake.request_list();
	assert_eq!(request_list.len(), 1);
	serde_json::from_str(&request_list[0]).unwrap()
}

fn fake_error(message: &str) -> FakeChannel {
	let fake = FakeChannel::new();
	let body = serde_json::json!({"result": null, "error": message}).to_string();
	fake.reply(Ok(body));
	fake
}

fn field_map() -> BTreeMap<String, String> {
	BTreeMap::from([("name".to_owned(), "Water".to_owned())])
}

fn model() -> Model {
	Model {
		name: "Chem".to_owned(),
		field_list: vec!["name".to_owned(), "symbol".to_owned()],
		css: ".card {}".to_owned(),
		template_list: vec![Template {
			name: "image".to_owned(),
			front: "{{name}}".to_owned(),
			back: "{{FrontSide}}".to_owned(),
		}],
	}
}

#[test]
fn sync_sends_sync() {
	let fake = fake_reply(&Value::Null);
	Client::new(&fake).sync().unwrap();
	assert_eq!(
		sent(&fake),
		parse(r#"{"action": "sync", "version": 6, "params": {}}"#)
	);
}

#[test]
fn client_sync_with_upload_sends_upload_true() {
	let fake = fake_reply(&Value::Null);
	Client::new(&fake).sync_with_upload().unwrap();
	assert_eq!(
		sent(&fake),
		parse(r#"{"action": "sync", "version": 6, "params": {"upload": true}}"#)
	);
}

#[test]
fn client_sync_with_upload_full_sync_status_is_full_sync_needed() {
	let text = "Sync status: AnkiWeb asks a one-way full sync";
	let fake = fake_error(text);
	assert_eq!(
		Client::new(&fake).sync_with_upload().unwrap_err(),
		Error::FullSyncNeeded(text.to_owned())
	);
}

#[test]
fn client_add_model_field_sends_model_field_add() {
	let fake = fake_reply(&Value::Null);
	Client::new(&fake)
		.add_model_field("Chem", "name_variant")
		.unwrap();
	assert_eq!(
		sent(&fake),
		parse(
			r#"{"action": "modelFieldAdd", "version": 6,
				"params": {"modelName": "Chem", "fieldName": "name_variant"}}"#
		)
	);
}

#[test]
fn client_add_model_template_sends_template() {
	let fake = fake_reply(&Value::Null);
	let template = model().template_list.remove(0);
	Client::new(&fake)
		.add_model_template("Chem", &template)
		.unwrap();
	assert_eq!(
		sent(&fake),
		parse(
			r#"{"action": "modelTemplateAdd", "version": 6,
				"params": {"modelName": "Chem",
					"template": {"Name": "image", "Front": "{{name}}", "Back": "{{FrontSide}}"}}}"#
		)
	);
}

#[test]
fn model_templates_reads_templates_by_name() {
	let fake = fake_reply(&parse(
		r#"{"image": {"Front": "{{name}}", "Back": "{{FrontSide}}"}}"#,
	));

	let result = Client::new(&fake).model_templates("Chem").unwrap();

	assert_eq!(result, model().template_list);
	assert_eq!(
		sent(&fake),
		parse(r#"{"action": "modelTemplates", "version": 6, "params": {"modelName": "Chem"}}"#)
	);
}

#[test]
fn model_templates_keep_reply_order() {
	let fake = FakeChannel::new();
	fake.reply(Ok(
		r#"{"result":{"fact":{"Front":"f","Back":"b"},"table":{"Front":"t","Back":"b"},"symbol":{"Front":"s","Back":"b"}},"error":null}"#
			.to_owned(),
	));

	let result = Client::new(&fake).model_templates("Chem").unwrap();

	let name_list: Vec<&str> = result
		.iter()
		.map(|template| template.name.as_str())
		.collect();
	assert_eq!(name_list, ["fact", "table", "symbol"]);
}

#[test]
fn model_templates_non_object_is_decode_error() {
	let fake = fake_reply(&parse("[1]"));
	let error = Client::new(&fake).model_templates("Chem").unwrap_err();
	assert!(
		matches!(&error, Error::Decode(message) if message.contains("object of card templates"))
	);
}

#[test]
fn model_templates_entry_without_side_is_decode_error() {
	let fake = fake_reply(&parse(r#"{"fact": {"Front": "f"}}"#));
	let error = Client::new(&fake).model_templates("Chem").unwrap_err();
	assert!(matches!(error, Error::Decode(_)));
}

#[test]
fn model_styling_reads_css() {
	let fake = fake_reply(&parse(r#"{"css": ".card {}"}"#));

	let result = Client::new(&fake).model_styling("Chem").unwrap();

	assert_eq!(result, ".card {}");
	assert_eq!(
		sent(&fake),
		parse(r#"{"action": "modelStyling", "version": 6, "params": {"modelName": "Chem"}}"#)
	);
}

#[test]
fn create_deck_sends_name() {
	let fake = fake_reply(&parse("12"));
	Client::new(&fake).create_deck("Chem").unwrap();
	assert_eq!(
		sent(&fake),
		parse(r#"{"action": "createDeck", "version": 6, "params": {"deck": "Chem"}}"#)
	);
}

#[test]
fn model_names_lists_models() {
	let fake = fake_reply(&parse(r#"["Basic"]"#));
	assert_eq!(Client::new(&fake).model_names().unwrap(), ["Basic"]);
	assert_eq!(
		sent(&fake),
		parse(r#"{"action": "modelNames", "version": 6, "params": {}}"#)
	);
}

#[test]
fn model_field_names_lists_fields() {
	let fake = fake_reply(&parse(r#"["name", "symbol"]"#));
	let result = Client::new(&fake).model_field_names("Chem").unwrap();
	assert_eq!(result, ["name", "symbol"]);
	assert_eq!(
		sent(&fake),
		parse(r#"{"action": "modelFieldNames", "version": 6, "params": {"modelName": "Chem"}}"#)
	);
}

#[test]
fn create_model_sends_fields_css_and_templates() {
	let fake = fake_reply(&parse("{}"));
	Client::new(&fake).create_model(&model()).unwrap();
	assert_eq!(
		sent(&fake),
		parse(
			r#"{"action": "createModel", "version": 6, "params": {
			"modelName": "Chem",
			"inOrderFields": ["name", "symbol"],
			"css": ".card {}",
			"isCloze": false,
			"cardTemplates": [{"Name": "image", "Front": "{{name}}", "Back": "{{FrontSide}}"}]
		}}"#
		)
	);
}

#[test]
fn update_model_sends_templates_then_styling() {
	let fake = fake_reply(&Value::Null);
	fake.reply(Ok(r#"{"result":null,"error":null}"#.to_owned()));
	Client::new(&fake).update_model(&model()).unwrap();
	let body_list: Vec<Value> = fake
		.request_list()
		.iter()
		.map(|request| serde_json::from_str(request).unwrap())
		.collect();
	assert_eq!(
		body_list,
		[
			parse(
				r#"{"action": "updateModelTemplates", "version": 6, "params": {"model": {
				"name": "Chem",
				"templates": {"image": {"Front": "{{name}}", "Back": "{{FrontSide}}"}}
			}}}"#
			),
			parse(
				r#"{"action": "updateModelStyling", "version": 6, "params": {"model": {
				"name": "Chem",
				"css": ".card {}"
			}}}"#
			),
		]
	);
}

#[test]
fn find_notes_returns_ids() {
	let fake = fake_reply(&parse("[1, 2]"));
	assert_eq!(Client::new(&fake).find_notes("deck:Chem").unwrap(), [1, 2]);
	assert_eq!(
		sent(&fake),
		parse(r#"{"action": "findNotes", "version": 6, "params": {"query": "deck:Chem"}}"#)
	);
}

#[test]
fn notes_info_flattens_fields() {
	let fake = fake_reply(&parse(
		r#"[{
		"noteId": 7,
		"modelName": "Chem",
		"tags": ["a"],
		"fields": {"name": {"value": "Water", "order": 0}},
		"mod": 99,
		"cards": [3, 4]
	}]"#,
	));
	let result = Client::new(&fake).notes_info(&[7]).unwrap();
	assert_eq!(result.len(), 1);
	assert_eq!(result[0].note_id, 7);
	assert_eq!(result[0].model_name, "Chem");
	assert_eq!(result[0].tag_list, ["a"]);
	assert_eq!(result[0].field, field_map());
	assert_eq!(result[0].modified, 99);
	assert_eq!(result[0].card_list, [3, 4]);
	assert_eq!(
		sent(&fake),
		parse(r#"{"action": "notesInfo", "version": 6, "params": {"notes": [7]}}"#)
	);
}

#[test]
fn add_note_returns_id() {
	let fake = fake_reply(&parse("55"));
	let note = NewNote {
		deck: "Chem".to_owned(),
		model: "Chem".to_owned(),
		field: field_map(),
		tag_list: vec!["a".to_owned()],
	};
	assert_eq!(Client::new(&fake).add_note(&note).unwrap(), 55);
	assert_eq!(
		sent(&fake),
		parse(
			r#"{"action": "addNote", "version": 6, "params": {"note": {
			"deckName": "Chem",
			"modelName": "Chem",
			"fields": {"name": "Water"},
			"tags": ["a"]
		}}}"#
		)
	);
}

#[test]
fn update_note_fields_sends_id_and_fields() {
	let fake = fake_reply(&Value::Null);
	Client::new(&fake)
		.update_note_fields(7, &field_map())
		.unwrap();
	assert_eq!(
		sent(&fake),
		parse(
			r#"{"action": "updateNoteFields", "version": 6, "params": {"note": {
			"id": 7,
			"fields": {"name": "Water"}
		}}}"#
		)
	);
}

#[test]
fn add_tags_sends_notes_and_tag() {
	let fake = fake_reply(&Value::Null);
	Client::new(&fake).add_tags(&[1, 2], "x").unwrap();
	assert_eq!(
		sent(&fake),
		parse(r#"{"action": "addTags", "version": 6, "params": {"notes": [1, 2], "tags": "x"}}"#)
	);
}

#[test]
fn delete_notes_sends_notes() {
	let fake = fake_reply(&Value::Null);
	Client::new(&fake).delete_notes(&[1, 2]).unwrap();
	assert_eq!(
		sent(&fake),
		parse(r#"{"action": "deleteNotes", "version": 6, "params": {"notes": [1, 2]}}"#)
	);
}

#[test]
fn remove_tags_sends_notes_and_tag() {
	let fake = fake_reply(&Value::Null);
	Client::new(&fake).remove_tags(&[1], "x").unwrap();
	assert_eq!(
		sent(&fake),
		parse(r#"{"action": "removeTags", "version": 6, "params": {"notes": [1], "tags": "x"}}"#)
	);
}

#[test]
fn store_media_file_sends_base64() {
	let fake = fake_reply(&parse(r#""a.jpg""#));
	Client::new(&fake).store_media_file("a.jpg", b"hi").unwrap();
	assert_eq!(
		sent(&fake),
		parse(
			r#"{"action": "storeMediaFile", "version": 6, "params": {
			"filename": "a.jpg",
			"data": "aGk="
		}}"#
		)
	);
}

#[test]
fn retrieve_media_file_decodes_base64() {
	let fake = fake_reply(&parse(r#""aGk=""#));
	let result = Client::new(&fake).retrieve_media_file("a.jpg").unwrap();
	assert_eq!(result, Some(b"hi".to_vec()));
	assert_eq!(
		sent(&fake),
		parse(r#"{"action": "retrieveMediaFile", "version": 6, "params": {"filename": "a.jpg"}}"#)
	);
}

#[test]
fn retrieve_media_file_false_is_none() {
	let fake = fake_reply(&parse("false"));
	assert_eq!(
		Client::new(&fake).retrieve_media_file("a.jpg").unwrap(),
		None
	);
}

#[test]
fn retrieve_media_file_bad_base64_is_decode_error() {
	let fake = fake_reply(&parse(r#""!!""#));
	let error = Client::new(&fake).retrieve_media_file("a.jpg").unwrap_err();
	assert!(matches!(error, Error::Decode(_)));
}

#[test]
fn cards_info_maps_card_fields() {
	let fake = fake_reply(&parse(
		r#"[
		{"cardId": 3, "note": 7, "ord": 1, "type": 0, "due": 12, "interval": 0, "lapses": 0},
		{"cardId": 4, "note": 7, "ord": 2, "type": 2, "due": 400, "interval": 30, "lapses": 1}
	]"#,
	));
	let result = Client::new(&fake).cards_info(&[3, 4]).unwrap();
	assert_eq!(result.len(), 2);
	assert_eq!(
		(result[0].card_id, result[0].note_id, result[0].ord),
		(3, 7, 1)
	);
	assert!(result[0].new);
	assert!(!result[1].new);
	assert_eq!((result[1].interval, result[1].lapses), (30, 1));
	assert_eq!((result[0].due, result[1].due), (12, 400));
	assert_eq!(
		sent(&fake),
		parse(r#"{"action": "cardsInfo", "version": 6, "params": {"cards": [3, 4]}}"#)
	);
}

#[test]
fn cards_info_reads_flag() {
	let fake = fake_reply(&parse(
		r#"[
		{"cardId": 3, "note": 7, "ord": 1, "type": 0, "due": 12, "interval": 0, "lapses": 0, "flag": 4},
		{"cardId": 4, "note": 7, "ord": 2, "type": 0, "due": 13, "interval": 0, "lapses": 0},
		{"cardId": 5, "note": 7, "ord": 3, "type": 0, "due": 14, "interval": 0, "lapses": 0, "flag": 0}
	]"#,
	));
	let result = Client::new(&fake).cards_info(&[3, 4, 5]).unwrap();
	assert_eq!(result[0].flag, Some(Flag::Blue));
	assert_eq!(result[1].flag, None);
	assert_eq!(result[2].flag, None);
}

#[test]
fn set_card_flag_sends_number() {
	let fake = fake_reply(&parse("null"));
	Client::new(&fake)
		.set_card_flag(3, Some(Flag::Red))
		.unwrap();
	assert_eq!(
		sent(&fake),
		parse(r#"{"action": "setCardFlag", "version": 6, "params": {"cards": [3], "flag": 1}}"#)
	);
}

#[test]
fn set_card_flag_none_sends_zero() {
	let fake = fake_reply(&parse("null"));
	Client::new(&fake).set_card_flag(3, None).unwrap();
	assert_eq!(
		sent(&fake),
		parse(r#"{"action": "setCardFlag", "version": 6, "params": {"cards": [3], "flag": 0}}"#)
	);
}

#[test]
fn reviews_of_cards_parses_string_keys() {
	let fake = fake_reply(&parse(
		r#"{"3": [{"id": 1000, "ivl": 5, "ease": 3}, {"id": 2000, "ivl": 0, "ease": 0}], "4": []}"#,
	));
	let result = Client::new(&fake).reviews_of_cards(&[3, 4]).unwrap();
	assert_eq!(result.len(), 2);
	assert_eq!(result[&3][0].time_ms, 1000);
	assert_eq!(result[&3][0].interval, 5);
	assert_eq!((result[&3][0].ease, result[&3][1].ease), (3, 0));
	assert_eq!(result[&4], Vec::new());
	assert_eq!(
		sent(&fake),
		parse(r#"{"action": "getReviewsOfCards", "version": 6, "params": {"cards": [3, 4]}}"#)
	);
}

#[test]
fn reviews_of_cards_bad_key_is_decode_error() {
	let fake = fake_reply(&parse(r#"{"x": []}"#));
	let error = Client::new(&fake).reviews_of_cards(&[3]).unwrap_err();
	assert!(matches!(error, Error::Decode(_)));
}

#[test]
fn set_new_position_sets_due() {
	let fake = fake_reply(&parse("[true]"));
	Client::new(&fake).set_new_position(3, 9).unwrap();
	assert_eq!(
		sent(&fake),
		parse(
			r#"{"action": "setSpecificValueOfCard", "version": 6, "params": {
			"card": 3,
			"keys": ["due"],
			"newValues": [9],
			"warning_check": true
		}}"#
		)
	);
}

#[test]
fn anki_error_is_reported() {
	let fake = fake_error("model was not found");
	let error = Client::new(&fake).model_field_names("x").unwrap_err();
	assert_eq!(error, Error::Anki("model was not found".to_owned()));
}

#[test]
fn bridge_error_is_bridge() {
	let fake = FakeChannel::new();
	fake.reply(Err(Error::Bridge("boom".to_owned())));
	assert_eq!(
		Client::new(&fake).sync().unwrap_err(),
		Error::Bridge("boom".to_owned())
	);
}

#[test]
fn fake_channel_without_queued_reply_is_bridge_error() {
	let fake = FakeChannel::new();
	assert!(matches!(
		Client::new(&fake).model_names().unwrap_err(),
		Error::Bridge(_)
	));
}

#[test]
fn malformed_reply_is_decode_error() {
	let fake = FakeChannel::new();
	fake.reply(Ok("nope".to_owned()));
	assert!(matches!(
		Client::new(&fake).sync().unwrap_err(),
		Error::Decode(_)
	));
}

#[test]
fn malformed_reply_error_shows_start_of_line() {
	let start = format!("stray {}", "x".repeat(194));
	let fake = FakeChannel::new();
	fake.reply(Ok(format!("{start}Z{}", "x".repeat(100))));

	let message = Client::new(&fake).sync().unwrap_err().to_string();

	assert!(message.ends_with(&format!(": {start}")), "{message}");
	assert!(!message.contains('Z'), "{message}");
}

#[test]
fn result_decode_error_omits_reply_line() {
	let fake = fake_reply(&parse(r#"{"card": "secret"}"#));

	let message = Client::new(&fake).model_names().unwrap_err().to_string();

	assert!(!message.contains("result"), "{message}");
}

#[test]
fn unexpected_result_shape_is_decode_error() {
	let fake = fake_reply(&parse("5"));
	assert!(matches!(
		Client::new(&fake).model_names().unwrap_err(),
		Error::Decode(_)
	));
}

#[test]
fn client_debug_names_type() {
	let fake = FakeChannel::new();
	assert_eq!(format!("{:?}", Client::new(&fake)), "Client { .. }");
}

fn fake_failure(count: usize) -> FakeChannel {
	let fake = FakeChannel::new();
	for _ in 0..count {
		fake.reply(Ok(r#"{"result":null,"error":"boom"}"#.to_owned()));
	}
	fake
}

#[test]
fn anki_error_propagates_from_every_action() {
	let fake = fake_failure(8);
	let client = Client::new(&fake);
	let boom = Error::Anki("boom".to_owned());
	assert_eq!(client.cards_info(&[1]).unwrap_err(), boom);
	assert_eq!(client.notes_info(&[1]).unwrap_err(), boom);
	assert_eq!(client.retrieve_media_file("a").unwrap_err(), boom);
	assert_eq!(client.reviews_of_cards(&[1]).unwrap_err(), boom);
	assert_eq!(client.update_model(&model()).unwrap_err(), boom);
	assert_eq!(client.model_templates("Chem").unwrap_err(), boom);
	assert_eq!(client.model_styling("Chem").unwrap_err(), boom);
	assert_eq!(client.set_new_position(1, 1).unwrap_err(), boom);
}

#[test]
fn set_new_position_false_is_anki_error_naming_card() {
	let fake = fake_reply(&parse("[false]"));
	let error = Client::new(&fake).set_new_position(3, 9).unwrap_err();
	assert!(matches!(&error, Error::Anki(message) if message.contains("card 3")));
}

#[test]
fn set_new_position_non_list_is_anki_error() {
	let fake = fake_reply(&parse("true"));
	let error = Client::new(&fake).set_new_position(3, 9).unwrap_err();
	assert!(matches!(&error, Error::Anki(message) if message.contains("card 3")));
}

#[test]
fn retrieve_media_file_other_results_are_decode_errors() {
	for reply in ["true", "null", "5", "[]", "{}"] {
		let fake = fake_reply(&parse(reply));
		let error = Client::new(&fake).retrieve_media_file("a.jpg").unwrap_err();
		assert!(matches!(error, Error::Decode(_)), "{reply}");
	}
}

#[test]
fn bad_tag_is_rejected_before_any_request() {
	let fake = FakeChannel::new();
	let client = Client::new(&fake);
	for tag in ["", "a b", "a\tb"] {
		assert!(matches!(client.add_tags(&[1], tag), Err(Error::Anki(_))));
		assert!(matches!(client.remove_tags(&[1], tag), Err(Error::Anki(_))));
	}
	assert_eq!(fake.request_list(), Vec::<String>::new());
}

#[test]
fn cards_info_keeps_suspended_new_and_learning_values() {
	let fake = fake_reply(&parse(
		r#"[
		{"cardId": 3, "note": 7, "ord": 0, "type": 0, "queue": -1, "due": 1, "interval": 0, "lapses": 0},
		{"cardId": 4, "note": 7, "ord": 1, "type": 1, "queue": 1, "due": 1, "interval": -600, "lapses": 2},
		{"cardId": 5, "note": 7, "ord": 2, "type": 3, "queue": 3, "due": 1, "interval": 0, "lapses": 1}
	]"#,
	));
	let result = Client::new(&fake).cards_info(&[3, 4, 5]).unwrap();
	assert!(result[0].new);
	assert!(!result[1].new);
	assert_eq!((result[1].interval, result[1].lapses), (-600, 2));
	assert!(!result[2].new);
	assert_eq!((result[2].interval, result[2].lapses), (0, 1));
}

#[test]
fn sync_status_is_full_sync_needed() {
	let text = "Sync status: AnkiWeb asks a one-way full sync";
	let fake = fake_error(text);

	assert_eq!(
		Client::new(&fake).sync().unwrap_err(),
		Error::FullSyncNeeded(text.to_owned())
	);
}

#[test]
fn sync_without_login_is_not_logged_in() {
	let text = "sync: auth not configured: no saved login: run learn login";
	let fake = fake_error(text);

	assert_eq!(
		Client::new(&fake).sync().unwrap_err(),
		Error::NotLoggedIn(text.to_owned())
	);
}

#[test]
fn other_sync_error_stays_anki_error() {
	let fake = fake_error("network down");

	assert_eq!(
		Client::new(&fake).sync().unwrap_err(),
		Error::Anki("network down".to_owned())
	);
}

#[test]
fn sync_status_text_from_other_action_stays_anki_error() {
	let fake = fake_error("Sync status 4");

	assert_eq!(
		Client::new(&fake).find_notes("x").unwrap_err(),
		Error::Anki("Sync status 4".to_owned())
	);
}

#[test]
fn login_sends_login() {
	let fake = fake_reply(&Value::Null);

	Client::new(&fake).login("user", "pass").unwrap();

	assert_eq!(
		sent(&fake),
		parse(
			r#"{"action": "login", "version": 6, "params": {
			"username": "user",
			"password": "pass"
		}}"#
		)
	);
}

#[test]
fn login_refused_is_anki_error() {
	let fake = fake_error("AnkiWeb ID or password was incorrect");

	assert_eq!(
		Client::new(&fake).login("user", "bad").unwrap_err(),
		Error::Anki("AnkiWeb ID or password was incorrect".to_owned())
	);
}

#[test]
fn client_has_unsynced_schema_change_sends_schema_changed() {
	let fake = fake_reply(&Value::Bool(true));
	assert!(Client::new(&fake).has_unsynced_schema_change().unwrap());
	assert_eq!(
		sent(&fake),
		parse(r#"{"action": "schemaChanged", "version": 6, "params": {}}"#)
	);
}

#[test]
fn client_has_unsynced_schema_change_false() {
	let fake = fake_reply(&Value::Bool(false));
	assert!(!Client::new(&fake).has_unsynced_schema_change().unwrap());
}

#[test]
fn client_has_unsynced_schema_change_non_bool_is_decode_error() {
	let fake = fake_reply(&Value::Null);
	assert!(matches!(
		Client::new(&fake).has_unsynced_schema_change(),
		Err(Error::Decode(_))
	));
}

fn setting_map(text: &str) -> SettingMap {
	serde_json::from_str(text).unwrap()
}

#[test]
fn client_settings_sends_get_settings() {
	let fake = fake_reply(&parse(
		r#"{"settings": {"collection/review": {"learn_ahead_secs": 1200},
			"deck/chemistry/daily_limit": {"new_per_day": 20}},
			"movedBack": [{"deck": "learn::chemistry", "preset": "Default"}]}"#,
	));

	let result = Client::new(&fake).settings(&["learn::chemistry"]).unwrap();

	assert_eq!(
		result,
		SettingRead {
			moved_back: vec![MovedBack {
				deck: "learn::chemistry".to_owned(),
				preset: "Default".to_owned(),
			}],
			setting: setting_map(
				r#"{"collection/review": {"learn_ahead_secs": 1200},
					"deck/chemistry/daily_limit": {"new_per_day": 20}}"#
			),
		}
	);
	assert_eq!(
		sent(&fake),
		parse(
			r#"{"action": "getSettings", "version": 6,
				"params": {"deckList": ["learn::chemistry"]}}"#
		)
	);
}

#[test]
fn client_set_settings_sends_subset() {
	let fake = fake_reply(&Value::Null);
	let subset =
		setting_map(r#"{"deck/chemistry/daily_limit": {"new_per_day": 25, "review_limit": null}}"#);

	Client::new(&fake)
		.set_settings(&["learn::chemistry"], &subset)
		.unwrap();

	assert_eq!(
		sent(&fake),
		parse(
			r#"{"action": "setSettings", "version": 6,
				"params": {"deckList": ["learn::chemistry"],
					"settings": {"deck/chemistry/daily_limit":
						{"new_per_day": 25, "review_limit": null}}}}"#
		)
	);
}

#[test]
fn client_set_settings_refusal_is_anki_error() {
	let fake = fake_error("setting is not nullable: new_per_day");

	let error = Client::new(&fake)
		.set_settings(&[], &SettingMap::new())
		.unwrap_err();

	assert_eq!(
		error,
		Error::Anki("setting is not nullable: new_per_day".to_owned())
	);
}

#[test]
fn client_optimize_fsrs_sends_deck_and_returns_changed_weight() {
	let fake = fake_reply(&parse(r#"{"outcome": "changed", "weight": [0.5, 1.25]}"#));

	let result = Client::new(&fake)
		.optimize_fsrs("learn::chemistry")
		.unwrap();

	assert_eq!(result, FsrsFit::Changed(vec![0.5_f64, 1.25_f64]));
	assert_eq!(
		sent(&fake),
		parse(
			r#"{"action": "optimizeFsrs", "version": 6,
				"params": {"deck": "learn::chemistry"}}"#
		)
	);
}

#[test]
fn client_optimize_fsrs_tells_unchanged_from_declined() {
	for (outcome, expected) in [
		("unchanged", FsrsFit::Unchanged),
		("declined", FsrsFit::Declined),
	] {
		let reply = format!(r#"{{"outcome": "{outcome}", "weight": [0.5]}}"#);
		let fake = fake_reply(&parse(&reply));

		let result = Client::new(&fake)
			.optimize_fsrs("learn::chemistry")
			.unwrap();

		assert_eq!(result, expected, "{outcome}");
	}
}

#[test]
fn client_optimize_fsrs_unknown_outcome_is_decode_error() {
	let fake = fake_reply(&parse(r#"{"outcome": "maybe", "weight": []}"#));

	let error = Client::new(&fake)
		.optimize_fsrs("learn::chemistry")
		.unwrap_err();

	assert!(matches!(error, Error::Decode(_)), "{error:?}");
}

#[test]
fn client_optimize_fsrs_refusal_is_anki_error() {
	let fake = fake_error("unknown deck: learn::nothing");

	let error = Client::new(&fake)
		.optimize_fsrs("learn::nothing")
		.unwrap_err();

	assert_eq!(
		error,
		Error::Anki("unknown deck: learn::nothing".to_owned())
	);
}

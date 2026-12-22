use serde_json::{Value, json};
use viptv_engine::stremio::{cards, detail_page, source_audio_languages};

fn title(fields: Value) -> Value {
    let mut meta = json!({"id":"tt1","type":"series","name":"Example"});
    for (key, value) in fields.as_object().unwrap() {
        meta[key] = value.clone();
    }
    meta
}

fn language(fields: Value) -> Option<String> {
    cards(&json!({"metas":[title(fields)]}).to_string(), "addon:one")
        .unwrap()
        .remove(0)
        .metadata
        .unwrap()
        .original_language
}

#[test]
fn an_explicit_original_language_is_normalised() {
    for (field, value, expected) in [
        ("original_language", "ja", "ja"),
        ("original_language", "Japanese", "ja"),
        ("originalLanguage", "jpn", "ja"),
        ("_originalLanguage", "eng", "en"),
        ("original_language", "cn", "zh"),
        ("original_language", "chi", "zh"),
        ("original_language", "zh", "zh"),
        ("original_language", "Mandarin", "zh"),
        ("original_language", "pt-BR", "pt"),
        ("original_language", "EN", "en"),
    ] {
        assert_eq!(
            language(json!({field: value})).as_deref(),
            Some(expected),
            "{field}={value}"
        );
    }
    assert_eq!(
        language(json!({"_providerArt":{"originalLanguage":"jpn"}})).as_deref(),
        Some("ja")
    );
}

#[test]
fn an_explicit_original_language_wins_over_spoken_languages_and_country() {
    assert_eq!(
        language(json!({"original_language":"ko","language":"Japanese","country":"Japan"}))
            .as_deref(),
        Some("ko")
    );
}

#[test]
fn one_spoken_language_is_the_original_and_wins_over_country() {
    assert_eq!(
        language(json!({"language":"Japanese","country":"United States"})).as_deref(),
        Some("ja")
    );
    assert_eq!(
        language(json!({"language":"Japanese, English"})),
        None
    );
}

#[test]
fn a_country_counts_only_when_every_country_speaks_the_same_language() {
    for (country, expected) in [
        (json!("Japan"), Some("ja")),
        (json!("jpn"), Some("ja")),
        (json!("South Korea"), Some("ko")),
        (json!("China"), Some("zh")),
        (json!("usa"), Some("en")),
        (json!("United Kingdom, United States"), Some("en")),
        (json!(["Japan"]), Some("ja")),
        (json!("Japan, South Korea"), None),
        (json!("Japan, China"), None),
        (json!("Japan, Canada"), None),
        (json!("Canada"), None),
        (json!("India"), None),
        (json!("Hong Kong"), None),
        (json!(""), None),
        (json!(7), None),
    ] {
        assert_eq!(
            language(json!({"country": country})).as_deref(),
            expected,
            "{country}"
        );
    }
}

#[test]
fn a_country_must_agree_with_the_spoken_languages() {
    assert_eq!(
        language(json!({"country":"Japan","language":"Japanese, English"})).as_deref(),
        Some("ja")
    );
    assert_eq!(
        language(json!({"country":"United States","language":"Spanish, Portuguese"})),
        None
    );
}

#[test]
fn ids_names_and_unreadable_values_are_not_evidence() {
    for fields in [
        json!({"id":"kitsu:12611","name":"Quan Zhi Gao Shou"}),
        json!({"id":"kitsu:1","name":"カウボーイビバップ"}),
        json!({"original_language":""}),
        json!({"original_language":"xx-not/a/tag"}),
        json!({"original_language":"unknown"}),
        json!({"original_language":"xx"}),
        json!({"original_language":"und"}),
        json!({"language":"Japanese, Klingon"}),
        json!({"original_language":null,"language":null,"country":null}),
    ] {
        assert_eq!(language(fields.clone()), None, "{fields}");
    }
}

#[test]
fn an_unknown_original_language_is_not_serialised() {
    let card = cards(&json!({"metas":[title(json!({}))]}).to_string(), "addon:one")
        .unwrap()
        .remove(0);
    let encoded = serde_json::to_value(&card).unwrap();
    assert!(encoded["metadata"].get("original_language").is_none());
}

#[test]
fn episodes_carry_the_title_language() {
    let meta = title(json!({
        "country":"Japan",
        "videos":[
            {"id":"tt1:1:1","season":1,"episode":1,"name":"One"},
            {"id":"tt1:1:2","season":1,"episode":2,"name":"Two","country":"China"}
        ]
    }));
    let detail =
        detail_page(&json!({"meta":meta}).to_string(), "addon:one", "series", "tt1", 0, 24)
            .unwrap();
    assert_eq!(detail.episodes.len(), 2);
    for episode in detail.episodes {
        assert_eq!(
            episode.metadata.unwrap().original_language.as_deref(),
            Some("ja")
        );
    }
}

#[test]
fn source_audio_reads_the_same_chinese_codes() {
    for code in ["cn", "chi", "zho", "Mandarin"] {
        assert_eq!(
            source_audio_languages(&json!({"audio_languages":[code]})),
            ["zh"],
            "{code}"
        );
    }
}

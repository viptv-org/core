#![cfg(feature = "runtime")]
use viptv_engine::{
    Error,
    preferences::{
        HdrPreference, MAX_SUBTITLE_LIFT, ProfilePreferences, SourceSelection, SubtitleEdge, SubtitleMode,
    },
    profile::ProfileConfiguration,
    store::Store,
};
#[test]
fn preference_revisions_are_scoped_persistent_and_do_not_revoke_media_configuration() {
    let mut store = Store::memory().unwrap();
    let profile = ProfileConfiguration::local("local".into(), "default".into(), "Default".into());
    store.save_profile(&profile, None).unwrap();
    let first = store.preferences(&profile.scope).unwrap();
    assert_eq!(first.revision, 0);
    let preferences = ProfilePreferences {
        preferred_audio_language: Some("en-US".into()),
        preferred_subtitle_language: Some("es".into()),
        subtitles_enabled: false,
        subtitle_mode: SubtitleMode::Never,
        source_selection: SourceSelection::Best,
        max_quality_height: Some(1080),
        ..ProfilePreferences::default()
    };
    let saved = store
        .update_preferences(&profile.scope, 0, preferences.clone())
        .unwrap();
    assert_eq!(saved.revision, 1);
    assert_eq!(
        store.preferences(&profile.scope).unwrap().preferences,
        preferences
    );
    assert_eq!(
        store
            .profile(&profile.scope)
            .unwrap()
            .unwrap()
            .scope
            .revision,
        0
    );
    assert!(matches!(
        store.update_preferences(&profile.scope, 0, preferences.clone()),
        Err(Error::Conflict)
    ));
    let mut other = profile.scope.clone();
    other.profile_id = "other".into();
    assert!(store.preferences(&other).is_err());
    let mut invalid = preferences;
    invalid.preferred_audio_language = Some("private\nvalue".into());
    assert!(matches!(
        store.update_preferences(&profile.scope, 1, invalid),
        Err(Error::InvalidQuery)
    ));
}
#[test]
fn subtitle_styles_migrate_defaults_and_reject_invalid_scale_or_css_values(){
 let old=serde_json::json!({"preferred_audio_language":null,"preferred_subtitle_language":null,"subtitles_enabled":true,"source_selection":"ask","max_quality_height":null});let mut prefs:ProfilePreferences=serde_json::from_value(old).unwrap();assert_eq!(prefs.subtitle_font_scale,1.0);assert_eq!(prefs.subtitle_text_color,"#FFFFFF");assert_eq!(prefs.subtitle_background_color,"#00000000");prefs.subtitle_text_color="url(private)".into();assert!(prefs.validate().is_err());prefs.subtitle_text_color="#00FF00".into();prefs.subtitle_background_color="#000000C0".into();prefs.subtitle_font_scale=1.4;assert!(prefs.validate().is_ok());prefs.subtitle_font_scale=0.0;assert!(prefs.validate().is_err());
}
#[test]
fn subtitle_mode_derives_from_legacy_rows_and_decides_enabled() {
    let legacy = |enabled: bool| {
        serde_json::json!({"preferred_audio_language":null,"preferred_subtitle_language":null,"subtitles_enabled":enabled,"source_selection":"ask","max_quality_height":null})
    };
    let on: ProfilePreferences = serde_json::from_value(legacy(true)).unwrap();
    assert_eq!((on.subtitle_mode, on.subtitles_enabled), (SubtitleMode::Always, true));
    let off: ProfilePreferences = serde_json::from_value(legacy(false)).unwrap();
    assert_eq!((off.subtitle_mode, off.subtitles_enabled), (SubtitleMode::Never, false));
    assert_eq!(on.hdr_preference, HdrPreference::Any);
    // A sent mode decides subtitles_enabled, even against a stale boolean.
    let mut foreign = legacy(false);
    foreign["subtitle_mode"] = serde_json::json!("foreign");
    foreign["hdr_preference"] = serde_json::json!("avoid");
    let foreign: ProfilePreferences = serde_json::from_value(foreign).unwrap();
    assert_eq!((foreign.subtitle_mode, foreign.subtitles_enabled), (SubtitleMode::Foreign, true));
    assert!(foreign.validate().is_ok());
    let wire = serde_json::to_value(&foreign).unwrap();
    assert_eq!(wire["subtitle_mode"], "foreign");
    assert_eq!(wire["subtitles_enabled"], true);
    assert_eq!(wire["hdr_preference"], "avoid");
    assert_eq!(serde_json::from_value::<ProfilePreferences>(wire).unwrap(), foreign);
    // GET always carries both fields, defaults included.
    let defaults = serde_json::to_value(ProfilePreferences::default()).unwrap();
    assert_eq!(defaults["subtitle_mode"], "always");
    assert_eq!(defaults["hdr_preference"], "any");
    for (key, value) in [("subtitle_mode", "sometimes"), ("hdr_preference", "maybe")] {
        let mut invalid = legacy(true);
        invalid[key] = serde_json::json!(value);
        assert!(serde_json::from_value::<ProfilePreferences>(invalid).is_err(), "{key}");
    }
    let mut unknown = legacy(true);
    unknown["autoplay"] = serde_json::json!(true);
    assert!(serde_json::from_value::<ProfilePreferences>(unknown).is_err());
    // An on/off-only client keeps `foreign` while subtitles stay on.
    assert_eq!(
        ProfilePreferences::from_update(legacy(true), &foreign).unwrap().subtitle_mode,
        SubtitleMode::Foreign
    );
    assert_eq!(
        ProfilePreferences::from_update(legacy(false), &foreign).unwrap().subtitle_mode,
        SubtitleMode::Never
    );
    let mut always = legacy(true);
    always["subtitle_mode"] = serde_json::json!("always");
    assert_eq!(
        ProfilePreferences::from_update(always, &foreign).unwrap().subtitle_mode,
        SubtitleMode::Always
    );
    let mut broken = foreign.clone();
    broken.subtitles_enabled = false;
    assert!(broken.validate().is_err());
}
#[test]
fn playback_preferences_keep_designed_defaults_and_migrate_legacy_rows() {
    let defaults = ProfilePreferences::default();
    assert!(defaults.next_episode_button);
    assert!(defaults.skip_intros);
    assert!(defaults.skip_credits);
    assert!(defaults.match_frame_rate);
    let legacy = serde_json::json!({"preferred_audio_language":null,"preferred_subtitle_language":null,"subtitles_enabled":true,"source_selection":"ask","max_quality_height":null});
    let migrated: ProfilePreferences = serde_json::from_value(legacy).unwrap();
    assert_eq!(
        (
            migrated.next_episode_button,
            migrated.skip_intros,
            migrated.skip_credits,
            migrated.match_frame_rate
        ),
        (true, true, true, true)
    );
    let wire = serde_json::to_value(&migrated).unwrap();
    assert_eq!(wire["next_episode_button"], true);
    assert_eq!(wire["skip_intros"], true);
    assert_eq!(wire["skip_credits"], true);
    assert_eq!(wire["match_frame_rate"], true);
    let mut chosen = wire;
    chosen["next_episode_button"] = serde_json::json!(false);
    chosen["skip_intros"] = serde_json::json!(false);
    chosen["skip_credits"] = serde_json::json!(false);
    chosen["match_frame_rate"] = serde_json::json!(false);
    let chosen: ProfilePreferences = serde_json::from_value(chosen).unwrap();
    assert_eq!(
        (
            chosen.next_episode_button,
            chosen.skip_intros,
            chosen.skip_credits,
            chosen.match_frame_rate
        ),
        (false, false, false, false)
    );
    assert!(chosen.validate().is_ok());
    assert_eq!(
        serde_json::from_value::<ProfilePreferences>(serde_json::to_value(&chosen).unwrap())
            .unwrap(),
        chosen
    );
    for key in ["next_episode_button", "skip_intros", "skip_credits", "match_frame_rate"] {
        let mut invalid = serde_json::json!({"preferred_audio_language":null,"preferred_subtitle_language":null,"subtitles_enabled":true,"source_selection":"ask","max_quality_height":null});
        invalid[key] = serde_json::json!("on");
        assert!(serde_json::from_value::<ProfilePreferences>(invalid).is_err(), "{key}");
    }
}
#[test]
fn rows_saved_before_skip_credits_read_with_both_skips_on() {
    let mut stored = serde_json::to_value(ProfilePreferences::default()).unwrap();
    stored.as_object_mut().unwrap().remove("skip_credits");
    stored["skip_intros"] = serde_json::json!(false);
    let migrated: ProfilePreferences = serde_json::from_value(stored).unwrap();
    assert!(migrated.skip_intros && migrated.skip_credits);
    let mut intros_only = serde_json::to_value(&migrated).unwrap();
    intros_only["skip_credits"] = serde_json::json!(false);
    let intros_only: ProfilePreferences = serde_json::from_value(intros_only).unwrap();
    assert!(intros_only.skip_intros && !intros_only.skip_credits);
}
#[test]
fn updates_without_skip_credits_keep_the_stored_credits_choice() {
    let previous = ProfilePreferences {
        skip_credits: false,
        ..Default::default()
    };
    let mut older_client = serde_json::to_value(&previous).unwrap();
    older_client.as_object_mut().unwrap().remove("skip_credits");
    older_client["skip_intros"] = serde_json::json!(false);
    let updated = ProfilePreferences::from_update(older_client.clone(), &previous).unwrap();
    assert!(!updated.skip_intros && !updated.skip_credits);
    older_client.as_object_mut().unwrap().remove("skip_intros");
    let updated = ProfilePreferences::from_update(older_client, &previous).unwrap();
    assert!(updated.skip_intros && !updated.skip_credits);
    let mut current = serde_json::to_value(&previous).unwrap();
    current["skip_credits"] = serde_json::json!(true);
    current["skip_intros"] = serde_json::json!(false);
    let updated = ProfilePreferences::from_update(current, &previous).unwrap();
    assert!(!updated.skip_intros && updated.skip_credits);
}
#[test]
fn remembered_source_reuse_defaults_true_round_trips_and_survives_older_clients() {
    let defaults = ProfilePreferences::default();
    assert!(defaults.remembered_source_reuse);
    let legacy = serde_json::json!({"preferred_audio_language":null,"preferred_subtitle_language":null,"subtitles_enabled":true,"source_selection":"ask","max_quality_height":null});
    let migrated: ProfilePreferences = serde_json::from_value(legacy.clone()).unwrap();
    assert!(migrated.remembered_source_reuse);
    let wire = serde_json::to_value(&migrated).unwrap();
    assert_eq!(wire["remembered_source_reuse"], true);
    let mut disabled = wire;
    disabled["remembered_source_reuse"] = serde_json::json!(false);
    let disabled: ProfilePreferences = serde_json::from_value(disabled).unwrap();
    assert!(!disabled.remembered_source_reuse);
    assert_eq!(
        serde_json::from_value::<ProfilePreferences>(serde_json::to_value(&disabled).unwrap())
            .unwrap(),
        disabled
    );
    // An older client omits the field; a full replacement keeps true.
    let kept = ProfilePreferences::from_update(legacy, &disabled).unwrap();
    assert!(kept.remembered_source_reuse);
}
#[test]
fn source_selection_defaults_to_best_while_preserving_explicit_ask() {
    let defaults = ProfilePreferences::default();
    assert_eq!(defaults.source_selection, SourceSelection::Best);
    let wire = serde_json::to_value(&defaults).unwrap();
    assert_eq!(wire["source_selection"], "best");

    let explicit_ask: ProfilePreferences = serde_json::from_value(serde_json::json!({
        "preferred_audio_language": null,
        "preferred_subtitle_language": null,
        "subtitles_enabled": true,
        "source_selection": "ask",
        "max_quality_height": null
    }))
    .unwrap();
    assert_eq!(explicit_ask.source_selection, SourceSelection::Ask);
    assert_eq!(
        serde_json::to_value(&explicit_ask).unwrap()["source_selection"],
        "ask"
    );

    let omitted: ProfilePreferences = serde_json::from_value(serde_json::json!({
        "preferred_audio_language": null,
        "preferred_subtitle_language": null,
        "subtitles_enabled": true,
        "max_quality_height": null
    }))
    .unwrap();
    assert_eq!(omitted.source_selection, SourceSelection::Best);
}
#[test]
fn subtitle_edge_and_lift_default_to_the_usual_look_and_survive_older_clients() {
    let legacy = serde_json::json!({"preferred_audio_language":null,"preferred_subtitle_language":null,"subtitles_enabled":true,"source_selection":"ask","max_quality_height":null});
    let migrated: ProfilePreferences = serde_json::from_value(legacy.clone()).unwrap();
    assert_eq!((migrated.subtitle_edge_style, migrated.subtitle_lift), (SubtitleEdge::Auto, 0));
    let wire = serde_json::to_value(&migrated).unwrap();
    assert_eq!(wire["subtitle_edge_style"], "auto");
    assert_eq!(wire["subtitle_lift"], 0);

    for edge in ["auto", "outline", "shadow", "none"] {
        let mut sent = wire.clone();
        sent["subtitle_edge_style"] = serde_json::json!(edge);
        sent["subtitle_lift"] = serde_json::json!(MAX_SUBTITLE_LIFT);
        let saved = ProfilePreferences::from_update(sent.clone(), &migrated).unwrap();
        assert!(saved.validate().is_ok(), "{edge}");
        assert_eq!(serde_json::to_value(&saved).unwrap(), sent);

        let kept = ProfilePreferences::from_update(legacy.clone(), &saved).unwrap();
        assert_eq!(kept.subtitle_edge_style, saved.subtitle_edge_style, "{edge}");
        assert_eq!(kept.subtitle_lift, MAX_SUBTITLE_LIFT);
    }

    let mut too_high = migrated.clone();
    too_high.subtitle_lift = MAX_SUBTITLE_LIFT + 1;
    assert!(too_high.validate().is_err());
    for (key, value) in [
        ("subtitle_edge_style", serde_json::json!("glow")),
        ("subtitle_edge_style", serde_json::Value::Null),
        ("subtitle_lift", serde_json::json!(-1)),
        ("subtitle_lift", serde_json::json!(2.5)),
        ("subtitle_lift", serde_json::json!("10")),
    ] {
        let mut invalid = wire.clone();
        invalid[key] = value.clone();
        assert!(ProfilePreferences::from_update(invalid, &migrated).is_err(), "{key}={value}");
    }
}

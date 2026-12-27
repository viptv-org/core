#![cfg(feature = "runtime")]
use viptv_engine::{
    Error, identity::MediaIdentity, presentation::Card, profile::ProfileConfiguration, store::Store,
};

fn card() -> Card {
    titled_card("fixture-film", "Fixture")
}

fn titled_card(id: &str, title: &str) -> Card {
    Card {
        identity: MediaIdentity {
            id: id.into(),
            kind: "movie".into(),
            ids: vec![],
            episode: None,
            edition: None,
        },
        provider_id: "addon:one".into(),
        title: title.into(),
        subtitle: None,
        description: None,
        poster: Some("https://images.example/signed.jpg?token=private".into()),
        landscape: Some("https://images.example/public.jpg".into()),
        logo: None,
        progress: None,
        badges: vec![],
        parent_identity: None,
        added_at_millis:None,
        released_at_millis:None,
        released_at_date:None,
        category:None,
        metadata:None,
        metadata_origin:None,
        direct_play: false,
    }
}

#[test]
fn history_is_profile_scoped_completion_survives_rewatch_and_private_art_is_not_stored() {
    let mut store = Store::memory().unwrap();
    let a = ProfileConfiguration::local("local".into(), "alice".into(), "Alice".into());
    let b = ProfileConfiguration::local("local".into(), "bob".into(), "Bob".into());
    store.save_profile(&a, None).unwrap();
    store.save_profile(&b, None).unwrap();
    store
        .record_playback(&a.scope, &card(), 30_000, 100_000, 1000)
        .unwrap();
    let first = store
        .playback(&a.scope, "movie", "fixture-film")
        .unwrap()
        .unwrap();
    assert!(first.can_resume());
    let mut short = first.clone();
    short.duration_millis = 5_000;
    short.position_millis = 2_000;
    assert_eq!(short.card().subtitle.as_deref(), Some("3s left"));
    assert_eq!(first.poster, None);
    assert_eq!(
        first.landscape.as_deref(),
        Some("https://images.example/public.jpg")
    );
    assert!(store.history(&b.scope, 10).unwrap().is_empty());
    store
        .record_playback(&b.scope, &card(), 20_000, 100_000, 900)
        .unwrap();
    store.clear_history(&a.scope).unwrap();
    assert!(store.history(&a.scope, 10).unwrap().is_empty());
    assert_eq!(store.history(&b.scope, 10).unwrap().len(), 1);
    store
        .record_playback(&a.scope, &card(), 97_000, 100_000, 2000)
        .unwrap();
    let completed = store.history(&a.scope, 10).unwrap().pop().unwrap();
    assert!(!completed.can_resume());
    assert_eq!(completed.completed_at_millis, Some(2000));
    store
        .record_playback(&a.scope, &card(), 10_000, 100_000, 3000)
        .unwrap();
    let rewatch = store
        .playback(&a.scope, "movie", "fixture-film")
        .unwrap()
        .unwrap();
    assert!(rewatch.can_resume());
    assert_eq!(rewatch.completed_at_millis, Some(2000));
    assert_eq!(
        store.record_playback(&b.scope, &card(), 170_000, 100_000, 3000),
        Err(Error::InvalidQuery)
    );
    assert_eq!(store.history(&b.scope, 10).unwrap().len(), 1);
}

#[test]
fn clock_step_backwards_cannot_reorder_history_or_rewind_last_watched() {
    let mut store = Store::memory().unwrap();
    let profile = ProfileConfiguration::local("local".into(), "alice".into(), "Alice".into());
    store.save_profile(&profile, None).unwrap();
    let ahead = titled_card("ahead", "Ahead");
    let behind = titled_card("behind", "Behind");
    store.save_favorite(&profile.scope, &ahead).unwrap();
    store
        .record_playback(&profile.scope, &ahead, 30_000, 100_000, 5_000)
        .unwrap();
    store
        .record_playback(&profile.scope, &behind, 30_000, 100_000, 4_000)
        .unwrap();
    store
        .record_playback(&profile.scope, &ahead, 70_000, 100_000, 2_000)
        .unwrap();
    let history = store.history(&profile.scope, 10).unwrap();
    assert_eq!(history[0].identity.id, "ahead");
    assert_eq!(history[1].identity.id, "behind");
    assert_eq!(history[0].updated_at_millis, 5_000);
    assert_eq!(history[0].position_millis, 70_000);
    assert_eq!(
        store.library_entries(&profile.scope).unwrap()[0]
            .statistics
            .last_watched_millis,
        Some(5_000)
    );
}

#[test]
fn two_device_interleaving_keeps_latest_position_and_never_rewinds_ordering() {
    let mut store = Store::memory().unwrap();
    let profile = ProfileConfiguration::local("local".into(), "alice".into(), "Alice".into());
    store.save_profile(&profile, None).unwrap();
    let card = card();
    let record = |store: &Store| {
        store
            .playback(&profile.scope, "movie", "fixture-film")
            .unwrap()
            .unwrap()
    };
    store
        .record_playback(&profile.scope, &card, 40_000, 100_000, 9_000)
        .unwrap();
    store
        .record_playback(&profile.scope, &card, 70_000, 100_000, 6_000)
        .unwrap();
    let stale = record(&store);
    assert_eq!(stale.updated_at_millis, 9_000);
    assert_eq!(stale.position_millis, 70_000);
    store
        .record_playback(&profile.scope, &card, 50_000, 100_000, 9_500)
        .unwrap();
    store
        .record_playback(&profile.scope, &card, 80_000, 100_000, 6_500)
        .unwrap();
    let later = record(&store);
    assert_eq!(later.updated_at_millis, 9_500);
    assert_eq!(later.position_millis, 80_000);
    assert!(later.can_resume());
}

#[test]
fn stale_completion_keeps_the_stored_completion_time() {
    let mut store = Store::memory().unwrap();
    let profile = ProfileConfiguration::local("local".into(), "alice".into(), "Alice".into());
    store.save_profile(&profile, None).unwrap();
    store
        .record_playback(&profile.scope, &card(), 30_000, 100_000, 5_000)
        .unwrap();
    store
        .record_playback(&profile.scope, &card(), 97_000, 100_000, 1_000)
        .unwrap();
    let completed = store
        .playback(&profile.scope, "movie", "fixture-film")
        .unwrap()
        .unwrap();
    assert_eq!(completed.updated_at_millis, 5_000);
    assert_eq!(completed.completed_at_millis, Some(5_000));
}

#[test]
fn opaque_episode_parent_survives_local_history_and_legacy_json_defaults() {
    let mut store = Store::memory().unwrap();
    let profile = ProfileConfiguration::local("local".into(), "alice".into(), "Alice".into());
    store.save_profile(&profile, None).unwrap();
    let mut episode = card();
    let mut parent = episode.identity.clone();
    parent.id = "opaque-parent".into();
    parent.kind = "series".into();
    episode.identity.id = "opaque-episode".into();
    episode.identity.kind = "series".into();
    episode.identity.episode = Some(viptv_engine::identity::EpisodeCoordinates {
        order: "aired".into(),
        season: Some(1),
        episode: 2,
    });
    episode.parent_identity = Some(parent.clone());
    store
        .record_playback(&profile.scope, &episode, 10_000, 100_000, 1000)
        .unwrap();
    let record = store.history(&profile.scope, 10).unwrap().pop().unwrap();
    assert_eq!(record.parent_identity, Some(parent.clone()));
    assert_eq!(record.card().parent_identity, Some(parent));
    let mut old = serde_json::to_value(record).unwrap();
    old.as_object_mut().unwrap().remove("parent_identity");
    assert!(
        serde_json::from_value::<viptv_engine::playback::PlaybackRecord>(old)
            .unwrap()
            .parent_identity
            .is_none()
    );
    let mut old = serde_json::to_value(episode).unwrap();
    old.as_object_mut().unwrap().remove("parent_identity");
    assert!(
        serde_json::from_value::<Card>(old)
            .unwrap()
            .parent_identity
            .is_none()
    );
}
#[test]
fn resume_caption_uses_typed_episode_coordinates_before_remaining_time_and_never_invents_season(){
 use viptv_engine::{identity::EpisodeCoordinates,playback::resume_caption};
 let mut identity=card().identity;assert_eq!(resume_caption(&identity,Some(22*60000)).as_deref(),Some("22m left"));assert_eq!(resume_caption(&identity,None),None);identity.kind="series".into();identity.episode=Some(EpisodeCoordinates{order:"aired".into(),season:Some(1),episode:1});assert_eq!(resume_caption(&identity,Some(22*60000)).as_deref(),Some("S1 E1 · 22m left"));assert_eq!(resume_caption(&identity,None).as_deref(),Some("S1 E1"));identity.episode.as_mut().unwrap().season=None;assert_eq!(resume_caption(&identity,Some(3000)).as_deref(),Some("E1 · 3s left"));assert_eq!(resume_caption(&identity,None).as_deref(),Some("E1"));identity.episode.as_mut().unwrap().episode=0;assert_eq!(resume_caption(&identity,Some(3000)).as_deref(),Some("E0 · 3s left"));identity.kind="movie".into();assert_eq!(resume_caption(&identity,Some(22*60000)).as_deref(),Some("22m left"));assert_eq!(resume_caption(&identity,None),None);
}
#[test]
fn episode_zero_progress_is_recorded_and_resumes_under_its_own_typed_coordinates(){
 use viptv_engine::identity::EpisodeCoordinates;
 let mut store=Store::memory().unwrap();
 let profile=ProfileConfiguration::local("local".into(),"alice".into(),"Alice".into());
 store.save_profile(&profile,None).unwrap();
 let mut prologue=card();
 prologue.identity.kind="series".into();
 prologue.identity.id="tt1:1:0".into();
 prologue.identity.episode=Some(EpisodeCoordinates{order:"aired".into(),season:Some(1),episode:0});
 store.record_playback(&profile.scope,&prologue,30_000,100_000,1000).unwrap();
 let saved=store.playback(&profile.scope,"series","tt1:1:0").unwrap().unwrap();
 assert!(saved.can_resume());
 assert_eq!(saved.identity.episode.as_ref().unwrap().episode,0);
 let entry=store.history(&profile.scope,10).unwrap().pop().unwrap();
 assert_eq!(entry.card().subtitle.as_deref(),Some("S1 E0 · 2m left"));
}

#[test]
fn a_stop_in_the_end_credits_completes_and_shows_watched() {
    use viptv_engine::playback::{reached_completion, reached_completion_seconds};
    assert!(reached_completion(1_329_000, 1_421_000));
    assert!(reached_completion(90_000, 100_000));
    assert!(!reached_completion(89_999, 100_000));
    assert!(!reached_completion(0, 0) && !reached_completion(1, 0));
    assert!(reached_completion_seconds(1329.0, 1421.0));
    assert!(!reached_completion_seconds(89.9, 100.0));
    assert!(!reached_completion_seconds(f64::NAN, 100.0) && !reached_completion_seconds(50.0, 0.0));
    let mut store = Store::memory().unwrap();
    let a = ProfileConfiguration::local("local".into(), "alice".into(), "Alice".into());
    store.save_profile(&a, None).unwrap();
    store
        .record_playback(&a.scope, &card(), 1_329_000, 1_421_000, 1000)
        .unwrap();
    let credits = store.history(&a.scope, 10).unwrap().pop().unwrap();
    assert_eq!(credits.completed_at_millis, Some(1000));
    assert_eq!(credits.times_watched, Some(1));
    assert!(!credits.can_resume());
    assert_eq!(credits.card().subtitle.as_deref(), Some("Watched"));
    store
        .record_playback(&a.scope, &card(), 1_400_000, 1_421_000, 2000)
        .unwrap();
    let after = store.playback(&a.scope, "movie", "fixture-film").unwrap().unwrap();
    assert_eq!(after.times_watched, Some(1));
    store
        .record_playback(&a.scope, &titled_card("other-film", "Other"), 1_270_000, 1_421_000, 3000)
        .unwrap();
    let short = store.playback(&a.scope, "movie", "other-film").unwrap().unwrap();
    assert_eq!(short.completed_at_millis, None);
    assert!(short.can_resume());
}

fn episode_card(id: &str, title: &str) -> Card {
    let mut episode = titled_card(id, title);
    episode.identity.kind = "series".into();
    episode.identity.episode = Some(viptv_engine::identity::EpisodeCoordinates {
        order: "aired".into(),
        season: Some(1),
        episode: 1,
    });
    episode.parent_identity = Some(MediaIdentity {
        id: format!("{id}-series"),
        kind: "series".into(),
        ids: vec![],
        episode: None,
        edition: None,
    });
    episode
}

#[test]
fn short_open_keeps_a_finished_title_until_five_percent_begins_a_rewatch() {
    for episode in [false, true] {
        let mut store = Store::memory().unwrap();
        let a = ProfileConfiguration::local("local".into(), "alice".into(), "Alice".into());
        store.save_profile(&a, None).unwrap();
        let card = if episode {
            episode_card("fixture-episode", "Episode")
        } else {
            titled_card("fixture-film", "Film")
        };
        let read = |store: &Store| {
            store
                .playback(&a.scope, &card.identity.kind, &card.identity.id)
                .unwrap()
                .unwrap()
        };
        store
            .record_playback(&a.scope, &card, 95_000, 100_000, 1_000)
            .unwrap();
        let finished = read(&store);
        assert_eq!(finished.position_millis, 95_000, "episode={episode}");
        assert_eq!(finished.completed_at_millis, Some(1_000), "episode={episode}");
        assert_eq!(finished.times_watched, Some(1), "episode={episode}");
        assert!(!finished.can_resume(), "episode={episode}");
        for (position, duration, at) in [
            (4_999, 100_000, 2_000),
            (1, 100_000, 500),
            (4_999, 0, 3_000),
            (95_000, 0, 3_000),
            (160_000, 0, 3_000),
            (50_000, 0, 1_000),
            (3_000, 100_000, 2_500),
        ] {
            store
                .record_playback(&a.scope, &card, position, duration, at)
                .unwrap();
            let unchanged = read(&store);
            let context = format!("episode={episode}, {position} of {duration}");
            assert_eq!(unchanged.position_millis, finished.position_millis, "{context}");
            assert_eq!(unchanged.duration_millis, finished.duration_millis, "{context}");
            assert_eq!(unchanged.updated_at_millis, finished.updated_at_millis, "{context}");
            assert_eq!(unchanged.completed_at_millis, finished.completed_at_millis, "{context}");
            assert_eq!(unchanged.times_watched, finished.times_watched, "{context}");
            assert!(!unchanged.can_resume(), "{context}");
            assert_eq!(unchanged.card().subtitle.as_deref(), Some("Watched"), "{context}");
        }
        store
            .record_playback(&a.scope, &card, 5_000, 100_000, 5_000)
            .unwrap();
        let rewatch = read(&store);
        assert_eq!(rewatch.position_millis, 5_000, "episode={episode}");
        assert_eq!(rewatch.duration_millis, 100_000, "episode={episode}");
        assert_eq!(rewatch.updated_at_millis, 5_000, "episode={episode}");
        assert_eq!(rewatch.completed_at_millis, Some(1_000), "episode={episode}");
        assert_eq!(rewatch.times_watched, Some(1), "episode={episode}");
        assert!(rewatch.can_resume(), "episode={episode}");
        store
            .record_playback(&a.scope, &card, 2_000, 100_000, 6_000)
            .unwrap();
        let back = read(&store);
        assert_eq!(back.position_millis, 2_000, "episode={episode}");
        assert_eq!(back.updated_at_millis, 6_000, "episode={episode}");
        assert_eq!(back.times_watched, Some(1), "episode={episode}");
        assert!(back.can_resume(), "episode={episode}");
        store
            .record_playback(&a.scope, &card, 95_000, 100_000, 7_000)
            .unwrap();
        let refinished = read(&store);
        assert_eq!(refinished.times_watched, Some(2), "episode={episode}");
        assert_eq!(refinished.completed_at_millis, Some(7_000), "episode={episode}");
        assert!(!refinished.can_resume(), "episode={episode}");
        store
            .record_playback(&a.scope, &card, 6_000, 100_000, 8_000)
            .unwrap();
        let again = read(&store);
        assert_eq!(again.position_millis, 6_000, "episode={episode}");
        assert_eq!(again.times_watched, Some(2), "episode={episode}");
        assert!(again.can_resume(), "episode={episode}");
        store
            .record_playback(&a.scope, &card, 95_000, 100_000, 9_000)
            .unwrap();
        store.clear_history(&a.scope).unwrap();
        store
            .record_playback(&a.scope, &card, 2_000, 100_000, 10_000)
            .unwrap();
        let unwatched = read(&store);
        assert_eq!(unwatched.position_millis, 2_000, "episode={episode}");
        assert_eq!(unwatched.updated_at_millis, 10_000, "episode={episode}");
        assert_eq!(unwatched.completed_at_millis, None, "episode={episode}");
        assert_eq!(unwatched.times_watched, Some(0), "episode={episode}");
        assert!(unwatched.can_resume(), "episode={episode}");
    }
}

#[test]
fn a_title_that_was_never_finished_saves_a_short_open() {
    for episode in [false, true] {
        let mut store = Store::memory().unwrap();
        let a = ProfileConfiguration::local("local".into(), "alice".into(), "Alice".into());
        store.save_profile(&a, None).unwrap();
        let card = if episode {
            episode_card("fresh-episode", "Episode")
        } else {
            titled_card("fresh-film", "Film")
        };
        store
            .record_playback(&a.scope, &card, 2_000, 100_000, 1_000)
            .unwrap();
        let saved = store
            .playback(&a.scope, &card.identity.kind, &card.identity.id)
            .unwrap()
            .unwrap();
        assert_eq!(saved.position_millis, 2_000, "episode={episode}");
        assert_eq!(saved.completed_at_millis, None, "episode={episode}");
        assert_eq!(saved.times_watched, Some(0), "episode={episode}");
        assert!(saved.can_resume(), "episode={episode}");
    }
}

#[test]
fn a_rewatch_reaches_five_percent_of_a_known_length() {
    use viptv_engine::playback::reached_rewatch;
    for (position, duration, expected) in [
        (0, 100_000, false),
        (4_999, 100_000, false),
        (5_000, 100_000, true),
        (71_049, 1_421_000, false),
        (71_050, 1_421_000, true),
        (1, 1, true),
        (0, 0, false),
        (3_000_000, 0, false),
        (u64::MAX, u64::MAX, true),
    ] {
        assert_eq!(reached_rewatch(position, duration), expected, "{position} of {duration}");
    }
}

#[test]
fn a_place_without_a_length_resumes_until_the_title_is_finished_at_or_after_it() {
    for episode in [false, true] {
        let mut store = Store::memory().unwrap();
        let a = ProfileConfiguration::local("local".into(), "alice".into(), "Alice".into());
        store.save_profile(&a, None).unwrap();
        let card = if episode {
            episode_card("no-length-episode", "Episode")
        } else {
            titled_card("no-length-film", "Film")
        };
        store.record_playback(&a.scope, &card, 300_000, 0, 1_000).unwrap();
        let saved = store.history(&a.scope, 10).unwrap().pop().unwrap();
        assert!(saved.can_resume(), "episode={episode}");
        assert!(!saved.finished(), "episode={episode}");
        assert_eq!((saved.position_millis, saved.duration_millis), (300_000, 0), "episode={episode}");
        assert_eq!(saved.completed_at_millis, None, "episode={episode}");
        assert_eq!(saved.times_watched, Some(0), "episode={episode}");
        assert_eq!(saved.card().progress, None, "episode={episode}");
        assert_eq!(saved.card().subtitle.as_deref(), episode.then_some("S1 E1"), "episode={episode}");
        for (completed_at, resumes) in [(999, true), (1_000, false), (1_001, false)] {
            let mut finished = saved.clone();
            finished.completed_at_millis = Some(completed_at);
            assert_eq!(finished.can_resume(), resumes, "episode={episode}, {completed_at}");
            assert_eq!(finished.finished(), !resumes, "episode={episode}, {completed_at}");
            assert_eq!(finished.card().subtitle.as_deref() == Some("Watched"), !resumes, "episode={episode}, {completed_at}");
        }
    }
}

#[test]
fn a_save_without_a_length_keeps_the_known_length_until_the_position_disproves_it() {
    let mut store = Store::memory().unwrap();
    let a = ProfileConfiguration::local("local".into(), "alice".into(), "Alice".into());
    store.save_profile(&a, None).unwrap();
    for (at, position, duration, stored, progress) in [
        (1_000, 300_000, 0, 0, None),
        (2_000, 600_000, 2_400_000, 2_400_000, Some(0.25)),
        (3_000, 1_200_000, 0, 2_400_000, Some(0.5)),
        (4_000, 600_000, 0, 2_400_000, Some(0.25)),
        (5_000, 2_190_000, 0, 0, None),
        (6_000, 2_500_000, 0, 0, None),
        (7_000, 600_000, 0, 0, None),
        (8_000, 750_000, 3_000_000, 3_000_000, Some(0.25)),
    ] {
        store.record_playback(&a.scope, &card(), position, duration, at).unwrap();
        let saved = store.playback(&a.scope, "movie", "fixture-film").unwrap().unwrap();
        assert_eq!(saved.position_millis, position, "{at}");
        assert_eq!(saved.duration_millis, stored, "{at}");
        assert_eq!(saved.progress(), progress, "{at}");
        assert_eq!(saved.completed_at_millis, None, "{at}");
        assert!(saved.can_resume(), "{at}");
    }
}

#[test]
fn a_finished_title_played_again_without_a_length_is_a_rewatch() {
    for (position, stored, progress) in [(5_000, 100_000, Some(0.05)), (50_000, 100_000, Some(0.5)), (160_001, 0, None)] {
        let mut store = Store::memory().unwrap();
        let a = ProfileConfiguration::local("local".into(), "alice".into(), "Alice".into());
        store.save_profile(&a, None).unwrap();
        let read = |store: &Store| store.playback(&a.scope, "movie", "fixture-film").unwrap().unwrap();
        store.record_playback(&a.scope, &card(), 95_000, 100_000, 1_000).unwrap();
        store.record_playback(&a.scope, &card(), position, 0, 2_000).unwrap();
        let rewatch = read(&store);
        assert_eq!((rewatch.position_millis, rewatch.duration_millis), (position, stored), "{position}");
        assert_eq!(rewatch.progress(), progress, "{position}");
        assert_eq!(rewatch.completed_at_millis, Some(1_000), "{position}");
        assert_eq!(rewatch.times_watched, Some(1), "{position}");
        assert!(rewatch.can_resume(), "{position}");
        store.record_playback(&a.scope, &card(), 1_000, 0, 3_000).unwrap();
        assert_eq!(read(&store).position_millis, 1_000, "{position}");
        assert!(read(&store).can_resume(), "{position}");
        store.record_playback(&a.scope, &card(), 95_000, 100_000, 4_000).unwrap();
        assert!(read(&store).finished(), "{position}");
        assert_eq!(read(&store).times_watched, Some(2), "{position}");
    }
}

#[test]
fn a_save_without_a_length_is_judged_by_the_length_that_was_known() {
    use viptv_engine::playback::{begins_rewatch, kept_length};
    for (position, duration, stored, expected) in [
        (300_000, 0, 0, 0),
        (300_000, 0, 1_200_000, 1_200_000),
        (1_079_999, 0, 1_200_000, 1_200_000),
        (1_080_000, 0, 1_200_000, 0),
        (1_300_000, 0, 1_200_000, 0),
        (300_000, 2_400_000, 1_200_000, 2_400_000),
        (1_100_000, 1_200_000, 0, 1_200_000),
    ] {
        assert_eq!(kept_length(position, duration, stored), expected, "{position} of {duration}, stored {stored}");
    }
    for (position, duration, finished_length, expected) in [
        (59_999, 0, 1_200_000, false),
        (60_000, 0, 1_200_000, true),
        (1_079_999, 0, 1_200_000, true),
        (1_080_000, 0, 1_200_000, false),
        (1_260_000, 0, 1_200_000, false),
        (1_260_001, 0, 1_200_000, true),
        (179_999, 0, 0, false),
        (180_000, 0, 0, true),
        (59_999, 1_200_000, 0, false),
        (60_000, 1_200_000, 60_000, true),
    ] {
        assert_eq!(begins_rewatch(position, duration, finished_length), expected, "{position} of {duration}, finished {finished_length}");
    }
}

#[test]
fn a_title_finished_without_a_length_starts_again_from_the_place_it_ended_at() {
    let mut store = Store::memory().unwrap();
    let a = ProfileConfiguration::local("local".into(), "alice".into(), "Alice".into());
    store.save_profile(&a, None).unwrap();
    store.record_playback(&a.scope, &card(), 1_200_000, 0, 1_000).unwrap();
    let mut ended = store.playback(&a.scope, "movie", "fixture-film").unwrap().unwrap();
    ended.completed_at_millis = Some(1_000);
    for (position, duration, at, stays) in [
        (59_999, 0, 2_000, true),
        (60_000, 0, 2_000, false),
        (60_000, 0, 1_000, true),
        (1_190_000, 0, 2_000, true),
        (1_260_001, 0, 2_000, false),
        (60_000, 1_200_000, 2_000, false),
    ] {
        assert_eq!(ended.stays_finished(position, duration, at), stays, "{position} of {duration} at {at}");
    }
    let mut marked = ended.clone();
    marked.position_millis = 0;
    assert!(marked.stays_finished(179_999, 0, 2_000));
    assert!(!marked.stays_finished(180_000, 0, 2_000));
    let mut unfinished = ended;
    unfinished.completed_at_millis = None;
    assert!(!unfinished.stays_finished(1, 0, 1));
}

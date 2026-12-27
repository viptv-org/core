use super::*;

const OUT: [&str; 3] = ["2020-01-06T00:00:00.000Z", "2020-01-13T00:00:00.000Z", "2020-01-20T00:00:00.000Z"];

fn correct(engine: &LocalEngine, card: &Card, action: &str, position: u64) -> Result<Value, CoreError> {
    let card = serde_json::to_string(card).unwrap();
    engine
        .correct_progress("default".into(), card, action.into(), position, 0)
        .map(|row| serde_json::from_str(&row).unwrap())
}

fn mark(engine: &LocalEngine, card: &Card, action: &str) -> Value {
    correct(engine, card, action, 0).unwrap()
}

fn history(engine: &LocalEngine) -> Vec<Value> {
    serde_json::from_str(&engine.history("default".into()).unwrap()).unwrap()
}

fn show(f: &Fixture, id: &str, released: &[&str]) -> DetailSnapshot {
    opened_episodes(&f.engine, &f.providers[0], id, episodes(id, released))
}

fn film(f: &Fixture) -> Card {
    detail(&f.engine, &hint(&f.engine, &f.providers[0], "movie", "film"), None)
}

fn assert_stands(row: &Value, position: f64, watched: bool, resumes: bool, context: &str) {
    assert_eq!(row["position"], json!(position), "{context}");
    assert_eq!(row["watched"], json!(watched), "{context}");
    assert_eq!(row["resume_active"], json!(resumes), "{context}");
}

#[test]
fn a_watched_episode_hands_its_place_to_the_next_one() {
    for id in ["private-show", "tt0000042"] {
        let f = fixture();
        let details = show(&f, id, &OUT);
        play(&f.engine, &details.episodes[0], HALF);
        let row = mark(&f.engine, &details.episodes[0], "watched");
        assert_stands(&row, 100.0, true, false, id);
        assert_eq!(row["duration"], json!(100.0), "{id}");
        assert_eq!(history(&f.engine), [row], "{id}");
        let next = only(&f.engine, id);
        assert_offers(&next, &format!("{id}:1:2"), "S1 E2 · The Long Way Round", id);

        let engine = restarted(&f);
        assert_offers(&only(&engine, id), &format!("{id}:1:2"), "S1 E2 · The Long Way Round", "after a restart");
        let never_played = mark(&engine, &next, "watched");
        assert_eq!(never_played["card"]["title"], "Paper Lanterns", "{id}");
        assert_eq!(never_played["episode_title"], "The Long Way Round", "{id}");
        assert_eq!(history(&engine).len(), 2, "{id}");
        assert_offers(&only(&engine, id), &format!("{id}:1:3"), "S1 E3 · High Water", "one that was never played");
    }
}

#[test]
fn an_unwatched_episode_is_offered_from_its_beginning() {
    for played in [HALF, FINISHED] {
        let f = fixture();
        let details = show(&f, "private-show", &OUT);
        play(&f.engine, &details.episodes[0], FINISHED);
        play(&f.engine, &details.episodes[1], played);
        let row = mark(&f.engine, &details.episodes[1], "unwatched");
        assert_stands(&row, 0.0, false, false, "in the history");
        assert_eq!(row["completed_at_millis"], Value::Null);

        let engine = restarted(&f);
        let card = only(&engine, "unwatched");
        assert_eq!(card.identity.id, "private-show:1:2");
        assert_eq!(card.subtitle.as_deref(), Some("S1 E2 · The Long Way Round"));
        assert_eq!(card.progress, Some(0.0));
        assert!(card.badges.is_empty());
        play(&engine, &card, 1_000);
        assert_stands(&history(&engine)[0], 1.0, false, true, "like one never finished");
    }
}

#[test]
fn an_unwatched_episode_of_unknown_length_stands_at_its_beginning() {
    let f = fixture();
    let details = show(&f, "private-show", &OUT);
    mark(&f.engine, &details.episodes[0], "watched");
    mark(&f.engine, &details.episodes[0], "unwatched");
    let card = only(&f.engine, "unwatched");
    assert_eq!((card.identity.id.as_str(), card.progress), ("private-show:1:1", Some(0.0)));
}

#[test]
fn an_episode_marked_behind_the_place_reached_leaves_it() {
    let f = fixture();
    let details = show(&f, "private-show", &OUT);
    play(&f.engine, &details.episodes[1], FINISHED);
    for action in ["watched", "unwatched"] {
        mark(&f.engine, &details.episodes[0], action);
        assert_offers(&only(&f.engine, action), "private-show:1:3", "S1 E3 · High Water", action);
    }
}

#[test]
fn a_film_leaves_the_list_and_returns_with_a_place() {
    let f = fixture();
    let film = film(&f);
    play(&f.engine, &film, HALF);
    for action in ["watched", "unwatched"] {
        mark(&f.engine, &film, action);
        assert!(row(&f.engine).is_empty(), "{action}");
        assert_eq!(history(&f.engine).len(), 1, "{action}");
    }
    assert_stands(&correct(&f.engine, &film, "position", 25_000).unwrap(), 25.0, false, true, "a place");
    assert_eq!(only(&restarted(&f), "a place").progress, Some(0.25));
    let resumes = |engine: &LocalEngine| {
        let opened: Value = serde_json::from_str(&engine.open_source(source(engine, &film, "https://media.example/film.mp4")).unwrap()).unwrap();
        opened["position_millis"].as_u64().unwrap()
    };
    assert_eq!(resumes(&f.engine), 25_000);
    assert_stands(&correct(&f.engine, &film, "position", 90_000).unwrap(), 90.0, true, false, "at its end");
    assert_eq!(resumes(&f.engine), 0);
}

#[test]
fn a_place_past_the_end_is_refused() {
    let f = fixture();
    let film = film(&f);
    play(&f.engine, &film, HALF);
    let before = history(&f.engine);
    assert!(correct(&f.engine, &film, "position", LENGTH + 1).is_err());
    assert!(correct(&f.engine, &film, "forgotten", 0).is_err());
    assert_eq!(history(&f.engine), before);
}

#[test]
fn a_length_nobody_knows_stays_unknown() {
    let f = fixture();
    let film = film(&f);
    let row = mark(&f.engine, &film, "watched");
    assert_stands(&row, 0.0, true, false, "watched");
    assert_eq!(row["duration"], json!(0.0));
    assert_eq!(row["card"]["subtitle"], "Watched");
    let row = correct(&f.engine, &film, "position", 720_000).unwrap();
    assert_stands(&row, 720.0, false, true, "a place");
    assert_eq!(only(&f.engine, "a place").progress, None);
}

#[test]
fn a_mark_on_the_card_is_not_kept_with_the_title() {
    let f = fixture();
    let mut shown = show(&f, "private-show", &OUT[..1]).episodes.remove(0);
    shown.badges = vec!["Watched".into(), "+1".into(), "4K".into()];
    let engine = restarted(&f);
    assert_eq!(mark(&engine, &shown, "unwatched")["card"]["badges"], json!(["4K"]));
}

#[test]
fn a_removed_title_stays_away_when_it_is_marked() {
    for (title, episode) in [("a film", None), ("the episode it stood at", Some(0)), ("one never played", Some(1))] {
        let f = fixture();
        let details = show(&f, "private-show", &OUT);
        let played = episode.map_or_else(|| film(&f), |_| details.episodes[0].clone());
        let marked = episode.map_or_else(|| played.clone(), |at| details.episodes[at].clone());
        play(&f.engine, &played, HALF);
        remove(&f.engine, &played);
        for (action, position) in [("watched", 0), ("unwatched", 0), ("position", 25_000)] {
            correct(&f.engine, &marked, action, position).unwrap();
            assert_away(&f.engine, &format!("{title}, {action}"));
            assert_away(&restarted(&f), &format!("{title}, {action}, after a restart"));
        }
        assert_eq!(history(&f.engine)[0]["card"]["identity"]["id"], json!(marked.identity.id), "{title}");
        played_at(&f.engine, &marked, HALF, LONG_AFTER);
        assert_eq!(only(&f.engine, title).identity.id, marked.identity.id, "{title}, played again");
    }
}

#[test]
fn a_marked_special_of_a_removed_series_stays_away_too() {
    let f = fixture();
    let videos = json!([
        {"id":"private-show:0:1","title":"Before","season":0,"episode":1,"released":OUT[0]},
        {"id":"private-show:1:1","title":"First Light","season":1,"episode":1,"released":OUT[0]},
    ]);
    let details = opened_episodes(&f.engine, &f.providers[0], "private-show", videos);
    let of = |id: &str| details.episodes.iter().find(|card| card.identity.id == id).unwrap();
    play(&f.engine, of("private-show:1:1"), HALF);
    remove(&f.engine, of("private-show:1:1"));
    mark(&f.engine, of("private-show:0:1"), "watched");
    assert_away(&f.engine, "a special nobody had played");
}

#[test]
fn a_marked_series_still_returns_with_an_episode_that_comes_out_later() {
    const BEFORE_THE_SECOND: u64 = 1_578_500_000_000;
    let f = fixture();
    let details = show(&f, "private-show", &OUT[..2]);
    played_at(&f.engine, &details.episodes[0], HALF, 10);
    removed_at(&f.engine, &details.episodes[0], BEFORE_THE_SECOND);
    assert_eq!(only(&f.engine, "it came out").identity.id, "private-show:1:1");
    mark(&f.engine, &details.episodes[0], "watched");
    assert_offers(&only(&f.engine, "marked"), "private-show:1:2", "S1 E2 · The Long Way Round", "marked");
    mark(&f.engine, &details.episodes[1], "watched");
    assert_watched(&only(&f.engine, "marked to the end"), "private-show:1:2", "marked to the end");
}

#[test]
fn a_title_of_an_addon_that_is_gone_can_still_be_marked() {
    let f = fixture();
    let film = film(&f);
    play(&f.engine, &film, HALF);
    f.engine.remove_addon(f.providers[0].clone()).unwrap();
    let engine = restarted(&f);
    let shown: Card = serde_json::from_value(history(&engine)[0]["card"].clone()).unwrap();
    assert_stands(&mark(&engine, &shown, "watched"), 100.0, true, false, "watched");
    let stranger = Card { identity: MediaIdentity { id: "never-played".into(), ..shown.identity.clone() }, ..shown };
    assert!(correct(&engine, &stranger, "watched", 0).is_err());
}

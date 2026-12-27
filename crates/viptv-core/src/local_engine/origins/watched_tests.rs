use super::*;
use viptv_engine::presentation::HomeSnapshot;

const OUT: [&str; 2] = ["2020-01-06T00:00:00.000Z", "2020-01-13T00:00:00.000Z"];

fn answers(plan: &Value, id: &str) -> String {
    let meta = json!({"id":id,"type":"movie","name":"Film","background":"https://images.example/film.jpg"});
    let answer = |request: &Value| json!({"id":request["id"],"body":json!({"metas":[meta]}).to_string()});
    plan["requests"].as_array().unwrap().iter().map(answer).collect::<Value>().to_string()
}

fn home(engine: &LocalEngine, plan: String, id: &str) -> HomeSnapshot {
    let plan: Value = serde_json::from_str(&plan).unwrap();
    let answers = answers(&plan, id);
    serde_json::from_str(&engine.project_home(plan["id"].as_str().unwrap().into(), answers).unwrap()).unwrap()
}

fn lists(engine: &LocalEngine, id: &str) -> Vec<(&'static str, Vec<Card>)> {
    let fresh = home(engine, engine.plan_home("default".into()).unwrap(), id);
    let warm: Value = serde_json::from_str(&engine.plan_home("default".into()).unwrap()).unwrap();
    let warm: HomeSnapshot =
        serde_json::from_str(&engine.prepared_home(warm["id"].as_str().unwrap().into()).unwrap()).unwrap();
    let search = home(engine, engine.plan_search("default".into(), "film".into()).unwrap(), id);
    let plan: Value =
        serde_json::from_str(&engine.plan_discover("default".into(), json!({"type":"movie"}).to_string()).unwrap()).unwrap();
    let discover: Value = serde_json::from_str(
        &engine.project_discover(plan["id"].as_str().unwrap().into(), answers(&plan, id)).unwrap(),
    )
    .unwrap();
    let cards = |home: &HomeSnapshot| {
        home.rows.iter().filter(|row| row.id != "continue").flat_map(|row| row.cards.clone()).collect::<Vec<_>>()
    };
    vec![
        ("Home", cards(&fresh)),
        ("the front of Home", fresh.hero.into_iter().chain(fresh.featured).collect()),
        ("Home from the device", cards(&warm)),
        ("Search", cards(&search)),
        ("Discover", serde_json::from_value(discover["cards"].clone()).unwrap()),
    ]
}

fn my_list(engine: &LocalEngine) -> Vec<Card> {
    let page: Value =
        serde_json::from_str(&engine.library_page("default".into(), json!({"source":"favorites"}).to_string()).unwrap()).unwrap();
    let list: Value = serde_json::from_str(&engine.library("default".into(), 0, 24).unwrap()).unwrap();
    let saved: HomeSnapshot = serde_json::from_str(&engine.home("default".into()).unwrap()).unwrap();
    let mut cards: Vec<Card> = serde_json::from_value(page["cards"].clone()).unwrap();
    cards.extend(serde_json::from_value::<Vec<Card>>(list["cards"].clone()).unwrap());
    cards.extend(saved.rows.into_iter().filter(|row| row.id == "favorites").flat_map(|row| row.cards));
    assert_eq!(cards.len(), 3);
    cards
}

fn row_of<'a>(home: &'a HomeSnapshot, provider: &str) -> &'a [Card] {
    &home.rows.iter().find(|row| row.provider_id == provider).unwrap().cards
}

fn save(engine: &LocalEngine, card: &Card) {
    engine.save_favorite("default".into(), scope(engine).revision, serde_json::to_string(card).unwrap()).unwrap()
}

fn cached(engine: &LocalEngine, card: &Card) -> DetailSnapshot {
    let page = engine
        .detail_page_for_origin(
            "default".into(),
            card.identity.kind.clone(),
            card.identity.id.clone(),
            serde_json::to_string(card).unwrap(),
            0,
            24,
        )
        .unwrap();
    serde_json::from_str(&page.unwrap()).unwrap()
}

fn assert_badges(cards: &[Card], badges: &[&str], context: &str) {
    assert!(!cards.is_empty(), "{context}");
    for card in cards {
        assert_eq!(card.badges, badges, "{context}");
        assert_eq!(card.progress, None, "{context}");
    }
}

#[test]
fn a_watched_film_says_so_wherever_it_is_listed() {
    let f = fixture();
    let shown = hint(&f.engine, &f.providers[0], "movie", "tt0000042");
    let film = detail(&f.engine, &shown, None);
    save(&f.engine, &film);
    for (position, badges) in [(HALF, vec![]), (FINISHED, vec!["Watched"])] {
        play(&f.engine, &film, position);
        for engine in [&f.engine, &restarted(&f)] {
            for (place, cards) in lists(engine, "tt0000042") {
                assert_badges(&cards, &badges, place);
            }
            assert_badges(&my_list(engine), &badges, "My List");
            assert_badges(&[detail(engine, &shown, None)], &badges, "Details");
            assert_badges(&[cached(engine, &shown).item], &badges, "Details from the device");
        }
    }
}

#[test]
fn a_film_seen_with_one_addon_is_watched_with_another_only_under_a_public_id() {
    for (id, badges) in [("tt0000042", vec!["Watched"]), ("film", vec![])] {
        let f = fixture();
        play(&f.engine, &detail(&f.engine, &hint(&f.engine, &f.providers[0], "movie", id), None), FINISHED);
        let other = detail(&f.engine, &hint(&f.engine, &f.providers[1], "movie", id), None);
        assert_badges(&[other], &badges, id);
        let home = home(&f.engine, f.engine.plan_home("default".into()).unwrap(), id);
        assert_badges(row_of(&home, &f.providers[0]), &["Watched"], id);
        assert_badges(row_of(&home, &f.providers[1]), &badges, id);
    }
}

#[test]
fn a_private_id_is_watched_until_it_names_another_film() {
    let f = fixture();
    let shown = hint(&f.engine, &f.providers[0], "movie", "film");
    play(&f.engine, &detail(&f.engine, &shown, Some("tt1111111")), FINISHED);
    let engine = restarted(&f);
    let home = home(&engine, engine.plan_home("default".into()).unwrap(), "film");
    assert_badges(row_of(&home, &f.providers[0]), &["Watched"], "the list doesn't know the public id");
    assert_badges(&[detail(&f.engine, &shown, Some("tt2222222"))], &[], "another film");
    assert_badges(&[detail(&f.engine, &shown, Some("tt1111111"))], &["Watched"], "the same film");
}

#[test]
fn details_say_which_episodes_are_watched_and_how_far_the_others_are() {
    for id in ["private-show", "tt0000042"] {
        let f = fixture();
        let details = opened_episodes(&f.engine, &f.providers[0], id, episodes(id, &[OUT[0], OUT[1], OUT[1]]));
        play(&f.engine, &details.episodes[0], FINISHED);
        play(&f.engine, &details.episodes[1], HALF);
        let engine = restarted(&f);
        let shown = hint(&engine, &f.providers[0], "series", id);
        let opened = opened_episodes(&engine, &f.providers[0], id, episodes(id, &[OUT[0], OUT[1], OUT[1]]));
        for details in [cached(&f.engine, &shown), opened, cached(&engine, &shown)] {
            let marks = details.episodes.iter().map(|card| (card.badges.join(","), card.progress)).collect::<Vec<_>>();
            assert_eq!(marks, [("Watched".to_owned(), None), (String::new(), Some(0.5)), (String::new(), None)], "{id}");
            assert!(details.item.badges.is_empty(), "{id}");
        }
    }
}

#[test]
fn only_the_viewer_makes_a_title_watched() {
    let f = fixture();
    let mut film = hint(&f.engine, &f.providers[0], "movie", "tt0000042");
    film.badges = vec!["4K".into(), "watched".into()];
    save(&f.engine, &film);
    assert_badges(&my_list(&f.engine), &["4K"], "saved with the badge");
    play(&f.engine, &film, FINISHED);
    assert_badges(&my_list(&f.engine), &["4K", "Watched"], "played");
    let current = scope(&f.engine);
    let stored = f.engine.store.lock().unwrap().favorites(&current, 0, 1).unwrap();
    assert_badges(&stored.cards, &["4K"], "stored");
}

#[test]
fn a_profile_does_not_see_what_another_one_watched() {
    let f = fixture();
    let film = detail(&f.engine, &hint(&f.engine, &f.providers[0], "movie", "tt0000042"), None);
    play(&f.engine, &film, FINISHED);
    let created: Value =
        serde_json::from_str(&f.engine.create_profile("other".into(), "Other".into(), None, None).unwrap()).unwrap();
    let other: Scope = serde_json::from_value(created["scope"].clone()).unwrap();
    let mut cards = [film];
    f.engine.store.lock().unwrap().mark_watched(&other, &mut cards).unwrap();
    assert_badges(&cards, &[], "the other profile");
}

use viptv_engine::{capabilities::Capability, stremio::*};

#[test]
fn manifest_catalogs_and_capabilities_are_independent() {
    let m=parse_manifest(r#"{"id":"a","name":"Provider","version":"1","resources":["catalog","meta","stream"],"catalogs":[{"id":"top","type":"movie","name":"Popular","extra":[{"name":"search"}]},{"id":"filtered","type":"series","extra":[{"name":"genre","isRequired":true}]}]}"#).unwrap();
    assert_eq!(m.catalogs.len(), 2);
    assert!(m.capabilities.contains(&Capability::Discovery));
    assert!(m.capabilities.contains(&Capability::Sources));
    assert!(m.catalogs[0].search);
    assert_eq!(
        catalog_url("https://example.com/manifest.json", &m.catalogs[0]).unwrap(),
        "https://example.com/catalog/movie/top.json"
    );
    assert!(m.catalogs[1].required_extras);
}

#[test]
fn large_manifest_keeps_catalogs_past_64_and_grants_tail_search_capability() {
    let mut catalogs: Vec<serde_json::Value> = (0..78)
        .map(|i| serde_json::json!({"id": format!("cat.{i}"), "type": "movie", "name": format!("Cat {i}")}))
        .collect();
    catalogs.push(serde_json::json!({
        "id": "search.movies",
        "type": "movie",
        "name": "Search Movies",
        "extra": [{"name": "search", "isRequired": true}]
    }));
    let raw = serde_json::json!({
        "id": "aiom",
        "name": "AIOMetadata",
        "version": "1.0.0",
        "resources": ["catalog", "meta"],
        "catalogs": catalogs
    })
    .to_string();
    let parsed = parse_manifest(&raw).unwrap();
    assert_eq!(parsed.catalogs.len(), 79);
    assert!(parsed.capabilities.contains(&Capability::Discovery));
    assert!(parsed.capabilities.contains(&Capability::Search));
}

#[test]
fn catalog_projection_does_not_use_a_poster_as_landscape_or_merge_unrelated_ids() {
    let cards=cards(r#"{"metas":[{"id":"tt123","type":"movie","name":"A","poster":"https://images.example/poster"},{"id":"tt123","type":"movie","name":"A duplicate"},{"id":"tt124","type":"movie","name":"B","background":"https://images.example/backdrop"}]}"#,"addon:7").unwrap();
    assert_eq!(cards.len(), 2);
    assert_eq!(cards[0].landscape, None);
    assert_eq!(cards[0].identity.ids[0].namespace, "imdb");
    assert_eq!(
        cards[1].landscape.as_deref(),
        Some("https://images.example/backdrop")
    );
}

#[test]
fn title_cast_is_bounded_to_three_top_billed_names() {
    let cards = cards(r#"{"metas":[
        {"id":"movie","type":"movie","name":"A","cast":["One","Two","Three","Four"]},
        {"id":"credits","type":"movie","name":"B","credits":{"cast":["P","Q"]}},
        {"id":"none","type":"movie","name":"C"}
    ]}"#, "addon:fixture").unwrap();
    assert_eq!(
        cards[0].metadata.as_ref().unwrap().cast,
        vec!["One", "Two", "Three"]
    );
    assert_eq!(
        cards[1].metadata.as_ref().unwrap().cast,
        vec!["P", "Q"]
    );
    assert!(cards[2].metadata.as_ref().unwrap().cast.is_empty());
}

#[test]
fn manifest_url_rejects_embedded_userinfo_and_unbounded_or_wrong_documents() {
    assert!(manifest_url("https://example.com/manifest.json").is_ok());
    assert!(manifest_url("https://name:password@example.com/manifest.json").is_err());
    assert!(manifest_url("https://example.com/catalog.json").is_err());
    assert!(parse_manifest("{}").is_err());
}

#[test]
fn a_listed_episode_zero_is_a_coordinate_like_any_other() {
    let raw = r#"{"meta":{"id":"tt123","type":"series","name":"Prologues","videos":[
        {"id":"tt123:1:0","season":1,"episode":0,"name":"Prologue"},
        {"id":"tt123:1:1","season":1,"number":1,"name":"One"},
        {"id":"tt123:2:0","season":2,"name":"Season two prologue"}]}}"#;
    let detail = detail(raw, "addon:a", "series", "tt123", 0).unwrap();
    let coordinates = detail
        .episodes
        .iter()
        .map(|card| {
            let episode = card.identity.episode.clone().unwrap();
            (card.identity.id.as_str(), episode.season, episode.episode)
        })
        .collect::<Vec<_>>();
    assert_eq!(
        coordinates,
        [
            ("tt123:1:0", Some(1), 0),
            ("tt123:1:1", Some(1), 1),
            ("tt123:2:0", Some(2), 0)
        ]
    );
    assert_eq!(
        detail
            .seasons
            .iter()
            .map(|season| (season.season, season.episode_count))
            .collect::<Vec<_>>(),
        [(Some(1), 2), (Some(2), 1)]
    );
    assert_eq!(detail.episodes[0].title, "Prologue");
}

#[test]
fn a_series_without_season_numbers_is_one_season_of_its_numbered_episodes() {
    let raw = r#"{"meta":{"id":"tt1","type":"series","name":"Flat","videos":[
        {"id":"tt1:1","episode":1,"released":"2020-01-01T00:00:00.000Z"},
        {"id":"tt1:2","episode":2,"released":"2020-01-08T00:00:00.000Z"}]}}"#;
    let detail = detail(raw, "addon:a", "series", "tt1", 0).unwrap();
    assert_eq!(
        detail
            .seasons
            .iter()
            .map(|season| (season.season, season.episode_count, season.offset))
            .collect::<Vec<_>>(),
        [(Some(1), 2, 0)]
    );
    assert!(detail.episodes.iter().all(|card| card
        .identity
        .episode
        .as_ref()
        .is_some_and(|episode| episode.season == Some(1))));
    assert_eq!(detail.episodes[1].identity.id, "tt1:2");
}

#[test]
fn details_keep_episode_identity_and_reject_other_titles() {
    let raw = r#"{"meta":{"id":"tt123","type":"series","name":"A series","videos":[{"id":"tt123:2:3","season":2,"episode":3,"title":"Episode three","thumbnail":"https://images.example/still"}]}}"#;
    let detail = detail(raw, "addon:a", "series", "tt123", 0).unwrap();
    assert_eq!(detail.item.identity.id, "tt123");
    assert_eq!(
        detail.episodes[0].parent_identity,
        Some(detail.item.identity.clone())
    );
    assert_eq!(detail.episodes[0].identity.id, "tt123:2:3");
    assert_eq!(
        detail.episodes[0].identity.episode.as_ref().unwrap().season,
        Some(2)
    );
    assert_eq!(
        detail.episodes[0].landscape.as_deref(),
        Some("https://images.example/still")
    );
    assert!(viptv_engine::stremio::detail(raw, "addon:a", "series", "tt999", 0).is_err());
}

#[test]
fn detail_season_index_uses_the_complete_verified_sorted_sequence_with_absent_season_as_season_one(){
 let mut videos=Vec::new();for season in [2,1]{for episode in (1..=30).rev(){videos.push(serde_json::json!({"id":format!("opaque-{season}-{episode}"),"title":format!("Episode {episode}"),"season":season,"episode":episode}));}}
 videos.push(serde_json::json!({"id":"special","title":"Special","season":0,"episode":1}));videos.push(serde_json::json!({"id":"unknown-season","title":"Known episode, absent season","episode":12}));videos.push(videos[0].clone());let body=serde_json::json!({"meta":{"id":"parent","name":"Series","type":"series","videos":videos}}).to_string();
 let first=detail(&body,"addon","series","parent",0).unwrap();assert_eq!(first.episodes.len(),24);assert_eq!(first.next_cursor.as_deref(),Some("24"));assert_eq!(first.seasons.iter().map(|s|(s.season,s.episode_count,s.offset)).collect::<Vec<_>>(),vec![(Some(0),1,0),(Some(1),31,1),(Some(2),30,32)]);
 let absent=first.episodes.iter().find(|e|e.identity.id=="unknown-season").unwrap().identity.episode.as_ref().unwrap();assert_eq!(absent.season,Some(1));assert_eq!(absent.episode,12);
 let second=detail(&body,"addon","series","parent",32).unwrap();assert_eq!(second.episodes[0].identity.id,"opaque-2-1");assert_eq!(second.episodes[23].identity.id,"opaque-2-24");assert_eq!(second.next_cursor.as_deref(),Some("56"));assert!(second.episodes.iter().all(|e|e.parent_identity.as_ref()==Some(&first.item.identity)));
 let terminal=detail(&body,"addon","series","parent",56).unwrap();assert_eq!(terminal.episodes.len(),6);assert!(terminal.next_cursor.is_none());assert_eq!(terminal.episodes.last().unwrap().identity.id,"opaque-2-30");
}

#[test]
fn large_title_detail_pages_have_bounded_limits_stable_season_offsets_and_exact_cursors(){
 let videos=(1..=2).flat_map(|season|(1..=750).rev().map(move|episode|serde_json::json!({"id":format!("opaque-{season}-{episode}"),"title":"Episode","season":season,"episode":episode}))).collect::<Vec<_>>();let body=serde_json::json!({"meta":{"id":"large-parent","type":"series","name":"Large title","videos":videos}}).to_string();
 let first=detail(&body,"addon","series","large-parent",0).unwrap();assert_eq!(first.episodes.len(),24);assert_eq!(first.next_cursor.as_deref(),Some("24"));
 let wide=viptv_engine::stremio::detail_page(&body,"addon","series","large-parent",0,96).unwrap();assert_eq!(wide.episodes.len(),96);assert_eq!(wide.next_cursor.as_deref(),Some("96"));assert_eq!(wide.seasons.iter().map(|s|(s.season,s.offset,s.episode_count)).collect::<Vec<_>>(),vec![(Some(1),0,750),(Some(2),750,750)]);
 let season=viptv_engine::stremio::detail_page(&body,"addon","series","large-parent",750,128).unwrap();assert_eq!(season.episodes.len(),128);assert_eq!(season.episodes[0].identity.id,"opaque-2-1");assert_eq!(season.next_cursor.as_deref(),Some("878"));
 let terminal=viptv_engine::stremio::detail_page(&body,"addon","series","large-parent",1490,96).unwrap();assert_eq!(terminal.episodes.len(),10);assert!(terminal.next_cursor.is_none());assert!(viptv_engine::stremio::detail_page(&body,"addon","series","large-parent",1500,1).unwrap().episodes.is_empty());
 for limit in [0,129,usize::MAX]{assert!(viptv_engine::stremio::detail_page(&body,"addon","series","large-parent",0,limit).is_err());}
}

#[test]
fn pure_tracking_manifest_is_valid_and_keeps_resource_scopes() {
    let m = parse_manifest(r#"{"id":"org.example.tracker","name":"Tracker","version":"1.0.0","types":["movie","series"],"catalogs":[],"resources":[{"name":"player","types":["movie","series"],"idPrefixes":["tt"]},{"name":"library","types":["series"],"idPrefixes":["tt","kitsu:"]}]}"#).unwrap();
    assert_eq!(m.capabilities, vec![Capability::Tracking]);
    assert_eq!(
        m.tracking,
        vec![
            TrackingResource {
                events: TrackingEvents::Player,
                types: Some(vec!["movie".into(), "series".into()]),
                id_prefixes: Some(vec!["tt".into()]),
            },
            TrackingResource {
                events: TrackingEvents::Library,
                types: Some(vec!["series".into()]),
                id_prefixes: Some(vec!["tt".into(), "kitsu:".into()]),
            },
        ]
    );
    assert!(m.wants_tracking(TrackingEvents::Player, "series", "tt0898266:9:17"));
    assert!(!m.wants_tracking(TrackingEvents::Player, "tv", "tt0898266"));
    assert!(!m.wants_tracking(TrackingEvents::Player, "movie", "kitsu:1"));
    assert!(m.wants_tracking(TrackingEvents::Library, "series", "kitsu:1"));
    assert!(!m.wants_tracking(TrackingEvents::Library, "movie", "tt1"));
}

#[test]
fn pure_player_and_pure_library_manifests_are_valid() {
    let player = parse_manifest(
        r#"{"id":"a","name":"Player","version":"1","resources":["player"]}"#,
    )
    .unwrap();
    assert_eq!(player.capabilities, vec![Capability::Tracking]);
    assert_eq!(
        player.tracking,
        vec![TrackingResource {
            events: TrackingEvents::Player,
            types: None,
            id_prefixes: None,
        }]
    );
    assert!(player.wants_tracking(TrackingEvents::Player, "anime", "anything"));
    assert!(!player.wants_tracking(TrackingEvents::Library, "anime", "anything"));

    let library = parse_manifest(
        r#"{"id":"a","name":"Library","version":"1","resources":["library"]}"#,
    )
    .unwrap();
    assert_eq!(library.capabilities, vec![Capability::Tracking]);
    assert_eq!(
        library.tracking,
        vec![TrackingResource {
            events: TrackingEvents::Library,
            types: None,
            id_prefixes: None,
        }]
    );
    assert!(library.wants_tracking(TrackingEvents::Library, "anime", "anything"));
    assert!(!library.wants_tracking(TrackingEvents::Player, "anime", "anything"));
}

#[test]
fn mixed_manifest_adds_tracking_beside_other_capabilities() {
    let m = parse_manifest(r#"{"id":"a","name":"Mixed","version":"1","types":["movie"],"idPrefixes":["tt"],"resources":["catalog","meta","stream","player","library"]}"#).unwrap();
    assert_eq!(
        m.capabilities,
        vec![
            Capability::Metadata,
            Capability::Sources,
            Capability::Tracking
        ]
    );
    assert_eq!(
        m.tracking,
        vec![
            TrackingResource {
                events: TrackingEvents::Player,
                types: Some(vec!["movie".into()]),
                id_prefixes: Some(vec!["tt".into()]),
            },
            TrackingResource {
                events: TrackingEvents::Library,
                types: Some(vec!["movie".into()]),
                id_prefixes: Some(vec!["tt".into()]),
            },
        ]
    );
    assert!(m.wants_tracking(TrackingEvents::Library, "movie", "tt1"));
    assert!(!m.wants_tracking(TrackingEvents::Player, "series", "tt1"));
}

#[test]
fn object_tracking_resources_fall_back_to_manifest_scopes() {
    let m = parse_manifest(r#"{"id":"a","name":"Fallback","version":"1","types":["movie","series"],"idPrefixes":["tt"],"resources":[{"name":"player","types":["movie"]},{"name":"library","idPrefixes":["kitsu:"]}]}"#).unwrap();
    assert_eq!(m.tracking[0].types, Some(vec!["movie".into()]));
    assert_eq!(m.tracking[0].id_prefixes, Some(vec!["tt".into()]));
    assert_eq!(
        m.tracking[1].types,
        Some(vec!["movie".into(), "series".into()])
    );
    assert_eq!(m.tracking[1].id_prefixes, Some(vec!["kitsu:".into()]));

    let open = parse_manifest(r#"{"id":"a","name":"Open","version":"1","resources":["library"]}"#).unwrap();
    assert!(open.wants_tracking(TrackingEvents::Library, "anime", "anything"));
}

#[test]
fn unknown_resources_are_ignored_and_never_make_a_manifest_valid() {
    let m = parse_manifest(r#"{"id":"a","name":"Mixed","version":"1","resources":["meta","addon_catalog",{"name":"scrobble"},7,{"name":"player"},"player"]}"#).unwrap();
    assert_eq!(m.capabilities, vec![Capability::Metadata, Capability::Tracking]);
    assert_eq!(m.tracking.len(), 1);
    assert!(parse_manifest(r#"{"id":"a","name":"Unknown","version":"1","resources":["addon_catalog",{"name":"scrobble"}]}"#).is_err());
}

#[test]
fn stremio_plugin_accepts_tracking_assignments() {
    let stremio = viptv_engine::capabilities::builtins()
        .into_iter()
        .find(|p| p.id == "stremio")
        .unwrap();
    assert!(stremio.capabilities.contains(&Capability::Tracking));
}

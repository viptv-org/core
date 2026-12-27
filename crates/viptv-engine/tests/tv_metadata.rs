#[cfg(feature = "runtime")]
use serde_json::json;
#[cfg(feature = "runtime")]
use viptv_engine::identity::ExternalId;
use viptv_engine::{
    identity::{EpisodeCoordinates, MediaIdentity},
    presentation::*,
    search,
};

fn card(kind: &str, id: &str, title: &str) -> Card {
    Card {
        metadata_origin: None,
        direct_play: false,
        identity: MediaIdentity {
            id: id.into(),
            kind: kind.into(),
            ids: vec![],
            episode: None,
            edition: None,
        },
        category: Some(kind.into()),
        metadata: Some(CardMetadata::default()),
        provider_id: "stremio".into(),
        title: title.into(),
        subtitle: None,
        description: None,
        poster: None,
        landscape: None,
        logo: None,
        progress: None,
        badges: vec![],
        parent_identity: None,
        added_at_millis: None,
        released_at_millis: None,
        released_at_date: None,
    }
}

fn episode_card(parent: &Card, season: u32, episode: u32, title: &str) -> Card {
    let mut card = parent.clone();
    card.parent_identity = Some(parent.identity.clone());
    card.identity.id = format!("{}:{season}:{episode}", parent.identity.id);
    card.identity.episode = Some(EpisodeCoordinates {
        order: "aired".into(),
        season: Some(season),
        episode,
    });
    card.title = title.into();
    card.subtitle = Some(format!("S{season} E{episode}"));
    card.description = None;
    card
}

#[test]
fn merged_search_ranks_exact_title_then_real_popularity_and_aliases() {
    let c = |title: &str, id: &str, votes: u64| {
        let mut item = card("movie", id, title);
        item.metadata = Some(CardMetadata {
            rating: Some(8.4),
            rating_votes: Some(votes),
            ..Default::default()
        });
        item
    };
    let mut cards = vec![
        c("Naruto OVA", "tt0000001", 300),
        c("Naruto", "tt0000002", 4),
        c("Naruto", "tt0000003", 150000),
        c("Other", "tt0000004", 1000000),
    ];
    search::rank(&mut cards, "  NARUTO ");
    assert_eq!(
        cards
            .iter()
            .map(|c| c.identity.id.as_str())
            .collect::<Vec<_>>(),
        vec!["tt0000003", "tt0000002", "tt0000001", "tt0000004"]
    );
}

#[cfg(feature = "runtime")]
#[test]
fn initial_hero_is_trending_and_never_personal_even_if_only_personal_rows_exist() {
    let c = |id: &str| {
        let mut item = card("movie", id, "Title");
        item.landscape = Some("https://images.example/fanart.jpg".into());
        item
    };
    let row = |id: &str, provider: &str, card: Card| HomeRow {
        browse: None,
        id: id.into(),
        title: id.into(),
        provider_id: provider.into(),
        state: RowState::Ready,
        cards: vec![card],
        next_cursor: None,
        message: None,
    };
    let rows = vec![
        row("continue", "library", c("tt0000001")),
        row("other", "stremio", c("tt0000002")),
        row("addon:movie:trending", "stremio", c("tt0000003")),
    ];
    assert_eq!(
        viptv_engine::home::select_hero(&rows).unwrap().identity.id,
        "tt0000003"
    );
    assert!(viptv_engine::home::select_hero(&rows[..1]).is_none());
}

#[test]
fn continue_episode_uses_parent_title_and_logo_without_changing_exact_episode_or_resume() {
    let mut parent = card("series", "tt0000042", "Parent Show");
    parent.description = Some("Parent overview".into());
    let mut episode = episode_card(&parent, 1, 1, "Pilot");
    episode.progress = Some(0.4);
    episode.subtitle = Some("20m left".into());
    let original = episode.identity.clone();
    let enriched = viptv_engine::presentation::enrich_card(&episode, &parent);
    assert_eq!(enriched.title, "Parent Show");
    assert_eq!(enriched.identity, original);
    assert_eq!(enriched.progress, Some(0.4));
    assert_eq!(enriched.subtitle.as_deref(), Some("20m left"));
    assert_eq!(enriched.description.as_deref(), Some("Parent overview"));
    parent.subtitle = Some("2024-".into());
    episode.subtitle = None;
    assert_eq!(viptv_engine::presentation::enrich_card(&episode, &parent).subtitle, None);
    let saved = card("series", "tt0000042", "Parent Show");
    assert_eq!(viptv_engine::presentation::enrich_card(&saved, &parent).subtitle.as_deref(), Some("2024-"));
}

#[cfg(feature = "runtime")]
#[test]
fn five_featured_titles_round_robin_trending_categories_and_exclude_personal_rows() {
    let c = |kind: &str, id: &str| {
        let mut item = card(kind, id, "Trending title");
        item.landscape = Some("https://images.example/fanart.jpg".into());
        item
    };
    let row = |id: &str, provider: &str, cards: Vec<Card>| HomeRow {
        browse: None,
        id: id.into(),
        title: id.into(),
        provider_id: provider.into(),
        state: RowState::Ready,
        cards,
        next_cursor: None,
        message: None,
    };
    let rows = vec![
        row("continue", "library", vec![c("series", "tt0000900")]),
        row("favorites", "library", vec![c("movie", "tt0000901")]),
        row(
            "addon:movie:trending",
            "stremio",
            vec![c("movie", "tt0000001"), c("movie", "tt0000002")],
        ),
        row(
            "addon:series:trending",
            "stremio",
            vec![c("series", "tt0000003"), c("series", "tt0000004")],
        ),
        row(
            "addon:anime:trending",
            "stremio",
            vec![c("series", "tt0000005"), c("series", "tt0000006")],
        ),
    ];
    let featured = viptv_engine::home::select_featured(&rows);
    assert_eq!(
        featured
            .iter()
            .map(|c| c.identity.id.as_str())
            .collect::<Vec<_>>(),
        vec![
            "tt0000001",
            "tt0000003",
            "tt0000005",
            "tt0000002",
            "tt0000004"
        ]
    );
    assert_eq!(
        viptv_engine::home::select_hero(&rows).unwrap().identity,
        featured[0].identity
    );
}

#[cfg(feature = "runtime")]
#[test]
fn featured_titles_are_unique_never_live_or_episodes_and_old_home_payloads_default_empty() {
    let mut parent = card("series", "tt0000001", "Show");
    parent.landscape = Some("https://images.example/fanart.jpg".into());
    let episode = episode_card(&parent, 1, 1, "Pilot");
    let live = viptv_engine::live::live_card(
        "channel".into(),
        "Live".into(),
        Some("https://image.example/live.png".into()),
        "live".into(),
    );
    let row = HomeRow {
        browse: None,
        id: "provider:top".into(),
        title: "Trending".into(),
        provider_id: "provider".into(),
        state: RowState::Ready,
        cards: vec![parent.clone(), parent.clone(), episode, live],
        next_cursor: None,
        message: None,
    };
    let featured = viptv_engine::home::select_featured(&[row]);
    assert_eq!(featured.len(), 1);
    assert_eq!(featured[0].identity, parent.identity);
    let old: HomeSnapshot = serde_json::from_value(json!({"scope":{"connection_id":"local","account_id":"local","profile_id":"default","revision":0},"revision":0,"hero":null,"rows":[],"complete":true})).unwrap();
    assert!(old.featured.is_empty());
}

#[cfg(feature = "runtime")]
#[test]
fn featured_shortlist_prefers_real_artwork_mapping_without_fetching_every_title() {
    let mut unknown = card("series", "opaque:1", "Unmapped");
    unknown.landscape = Some("https://images.example/fanart.jpg".into());
    let mut known = card("series", "opaque:2", "Mapped");
    known.landscape = Some("https://images.example/fanart.jpg".into());
    known.identity.ids.push(ExternalId {
        namespace: "imdb".into(),
        value: "tt123".into(),
    });
    let row = HomeRow {
        browse: None,
        id: "addon:anime:trending".into(),
        title: "Trending Anime".into(),
        provider_id: "stremio".into(),
        state: RowState::Ready,
        cards: vec![unknown, known],
        next_cursor: None,
        message: None,
    };
    let featured = viptv_engine::home::select_featured(&[row]);
    assert_eq!(featured[0].title, "Mapped");
    assert_eq!(featured.len(), 2);
}

use serde_json::json;
use viptv_engine::{
    capabilities::{Capability, ExecutionMode},
    identity::MediaIdentity,
    origin::{MetadataOrigin, shared_identity},
    presentation::{Card, DetailSnapshot},
    profile::{IntegrationConnection, ProfileAssignment, ProfileConfiguration},
    registry::Registry,
};

fn origin(
    provider_id: &str,
    connection_id: Option<&str>,
    incarnation: Option<&str>,
) -> MetadataOrigin {
    MetadataOrigin {
        provider_id: provider_id.into(),
        connection_id: connection_id.map(str::to_owned),
        incarnation: incarnation.map(str::to_owned),
    }
}

#[test]
fn iptv_origins_require_a_canonical_provider_connection() {
    let hex = "0123456789abcdef0123456789abcdef";
    for valid in [
        origin("iptv", Some("iptv:1"), None),
        origin("iptv", Some("iptv:4821"), None),
        origin("iptv", Some("iptv:7"), Some(hex)),
        origin("stremio", Some("addon:1"), Some(hex)),
        origin("simkl", None, None),
    ] {
        assert!(valid.validate().is_ok(), "{valid:?}");
        assert!(valid.key().is_ok());
    }
    for invalid in [
        origin("iptv", None, None),
        origin("iptv", Some(""), None),
        origin("iptv", Some("iptv:"), None),
        origin("iptv", Some("iptv:0"), None),
        origin("iptv", Some("iptv:01"), None),
        origin("iptv", Some("iptv:-1"), None),
        origin("iptv", Some("iptv:+1"), None),
        origin("iptv", Some("iptv:1:2"), None),
        origin("iptv", Some("iptv:abc"), None),
        origin("iptv", Some("iptv:99999999999999999999"), None),
        origin("iptv", Some("addon:1"), None),
        origin("iptv", Some("xtream:1"), None),
        origin(
            "iptv",
            Some("iptv:1"),
            Some("ABCDEF0123456789ABCDEF0123456789"),
        ),
        origin("iptv", Some("iptv:1"), Some("short")),
        origin("xtream", Some("iptv:1"), None),
        origin("IPTV", Some("iptv:1"), None),
        origin("", Some("iptv:1"), None),
        origin("stremio", Some("addon:1"), None),
        origin("simkl", Some("iptv:1"), None),
    ] {
        assert!(invalid.validate().is_err(), "{invalid:?}");
    }
}

#[test]
fn provider_owned_iptv_ids_stay_private_identities() {
    for (kind, id) in [("movie", "iptv:1:movie:42"), ("series", "iptv:1:series:9")] {
        let identity: MediaIdentity =
            serde_json::from_value(json!({"kind":kind,"id":id,"ids":[]})).unwrap();
        assert!(!shared_identity(&identity));
    }
}

fn iptv_card() -> serde_json::Value {
    json!({
        "identity":{"kind":"movie","id":"iptv:1:movie:42","ids":[]},
        "provider_id":"iptv:1",
        "metadata_origin":{"provider_id":"iptv","connection_id":"iptv:1"},
        "title":"Regional Feature",
        "badges":[]
    })
}

#[test]
fn direct_play_defaults_false_and_is_omitted_until_set() {
    let card: Card = serde_json::from_value(iptv_card()).unwrap();
    assert!(!card.direct_play);
    let wire = serde_json::to_value(&card).unwrap();
    assert!(wire.get("direct_play").is_none());

    let mut payload = iptv_card();
    payload["direct_play"] = json!(true);
    let card: Card = serde_json::from_value(payload).unwrap();
    assert!(card.direct_play);
    card.metadata_origin.as_ref().unwrap().validate().unwrap();
    let wire = serde_json::to_value(&card).unwrap();
    assert_eq!(wire["direct_play"], true);
    let back: Card = serde_json::from_value(wire).unwrap();
    assert!(back.direct_play);
    assert!(back.validate_library().is_ok());
}

#[test]
fn direct_play_survives_detail_snapshots_and_parent_enrichment() {
    let mut item = iptv_card();
    item["identity"] = json!({"kind":"series","id":"iptv:1:series:9","ids":[]});
    item["direct_play"] = json!(true);
    let mut episode = item.clone();
    episode["identity"] = json!({"kind":"series","id":"iptv:1:episode:77","ids":[],"episode":{"order":"aired","season":1,"episode":2}});
    episode["parent_identity"] = json!({"kind":"series","id":"iptv:1:series:9","ids":[]});
    let snapshot: DetailSnapshot = serde_json::from_value(json!({
        "item": item,
        "episodes": [episode],
        "next_cursor": null
    }))
    .unwrap();
    assert!(snapshot.item.direct_play);
    assert!(snapshot.episodes[0].direct_play);
    let mut metadata: Card = serde_json::from_value(iptv_card()).unwrap();
    metadata.identity = snapshot.item.identity.clone();
    metadata.description = Some("Plot".into());
    let enriched = viptv_engine::presentation::enrich_card(&snapshot.episodes[0], &metadata);
    assert!(enriched.direct_play);
    assert_eq!(enriched.description.as_deref(), Some("Plot"));
}

fn connection(id: &str, plugin: &str, capabilities: Vec<Capability>) -> IntegrationConnection {
    IntegrationConnection {
        id: id.into(),
        plugin_id: plugin.into(),
        account_id: "account".into(),
        private_profile_id: None,
        name: id.into(),
        enabled: true,
        revision: 0,
        capabilities,
    }
}

fn profile(connections: &[IntegrationConnection]) -> ProfileConfiguration {
    let mut profile =
        ProfileConfiguration::local("account".into(), "profile".into(), "Profile".into());
    profile.mode = ExecutionMode::Server;
    profile.assignments = connections
        .iter()
        .map(|c| ProfileAssignment {
            connection_id: c.id.clone(),
            enabled: c.capabilities.clone(),
        })
        .collect();
    profile
}

fn ids(selected: Vec<&IntegrationConnection>) -> Vec<&str> {
    selected.into_iter().map(|c| c.id.as_str()).collect()
}

#[test]
fn xtream_catalogs_join_search_and_discovery_but_not_metadata_routing() {
    let all = vec![
        Capability::Search,
        Capability::Discovery,
        Capability::Metadata,
    ];
    let connections = vec![
        connection("addon:1", "stremio", all.clone()),
        connection(
            "iptv:1",
            "xtream",
            vec![
                Capability::LiveTv,
                Capability::Sources,
                Capability::Search,
                Capability::Discovery,
            ],
        ),
        connection(
            "m3u:1",
            "m3u",
            vec![Capability::LiveTv, Capability::Sources],
        ),
    ];
    let mut profile = profile(&connections);
    let registry = Registry::builtin();
    assert_eq!(
        ids(registry
            .connections_for(&profile, &connections, Capability::Search)
            .unwrap()),
        vec!["addon:1", "iptv:1"]
    );
    assert_eq!(
        ids(registry
            .connections_for(&profile, &connections, Capability::Discovery)
            .unwrap()),
        vec!["addon:1", "iptv:1"]
    );
    assert_eq!(
        ids(registry
            .connections_for(&profile, &connections, Capability::Metadata)
            .unwrap()),
        vec!["addon:1"]
    );

    profile.assignments[1]
        .enabled
        .retain(|c| !matches!(c, Capability::Search | Capability::Discovery));
    for capability in [Capability::Search, Capability::Discovery] {
        assert_eq!(
            ids(registry
                .connections_for(&profile, &connections, capability)
                .unwrap()),
            vec!["addon:1"]
        );
    }
}

#[test]
fn catalog_capabilities_need_both_plugin_and_connection_support() {
    let connections = vec![
        connection("addon:1", "stremio", vec![Capability::Discovery]),
        connection("iptv:1", "xtream", vec![Capability::LiveTv]),
        connection(
            "m3u:1",
            "m3u",
            vec![Capability::LiveTv, Capability::Discovery],
        ),
    ];
    let registry = Registry::builtin();
    let mut profile = profile(&connections);
    profile.assignments[1].enabled = vec![Capability::Discovery];
    assert!(
        registry
            .connections_for(&profile, &connections, Capability::Discovery)
            .is_err()
    );
    profile.assignments[1].enabled = vec![Capability::LiveTv];
    assert!(
        registry
            .connections_for(&profile, &connections, Capability::Discovery)
            .is_err()
    );
    profile.assignments[2].enabled = vec![Capability::LiveTv];
    assert_eq!(
        ids(registry
            .connections_for(&profile, &connections, Capability::Discovery)
            .unwrap()),
        vec!["addon:1"]
    );
}

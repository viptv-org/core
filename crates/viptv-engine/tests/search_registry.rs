use viptv_engine::{
    Error,
    capabilities::{Capability, ExecutionMode},
    profile::{IntegrationConnection, ProfileAssignment, ProfileConfiguration},
    registry::Registry,
};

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

fn fixture() -> (ProfileConfiguration, Vec<IntegrationConnection>) {
    let mut profile =
        ProfileConfiguration::local("account".into(), "profile".into(), "Profile".into());
    profile.mode = ExecutionMode::Server;
    let connections = vec![
        connection(
            "addon:1",
            "stremio",
            vec![
                Capability::Search,
                Capability::Metadata,
                Capability::Discovery,
            ],
        ),
        connection(
            "addon:2",
            "stremio",
            vec![
                Capability::Search,
                Capability::Metadata,
                Capability::Discovery,
            ],
        ),
        connection(
            "xtream:1",
            "xtream",
            vec![Capability::LiveTv, Capability::Sources, Capability::Metadata],
        ),
        connection(
            "simkl:1",
            "simkl",
            vec![Capability::Tracking, Capability::Authorization],
        ),
    ];
    profile.assignments = connections
        .iter()
        .map(|c| ProfileAssignment {
            connection_id: c.id.clone(),
            enabled: c.capabilities.clone(),
        })
        .collect();
    (profile, connections)
}

#[test]
fn search_uses_all_assigned_plugins_while_metadata_and_discovery_keep_default() {
    let (mut profile, connections) = fixture();
    let registry = Registry::builtin();
    for configured in ["stremio", "simkl"] {
        profile.browsing_plugin = configured.into();
        assert_eq!(
            registry
                .connections_for(&profile, &connections, Capability::Search)
                .unwrap()
                .iter()
                .map(|c| c.id.as_str())
                .collect::<Vec<_>>(),
            vec!["addon:1", "addon:2"]
        );
        for capability in [Capability::Metadata, Capability::Discovery] {
            let selected = registry
                .connections_for(&profile, &connections, capability)
                .unwrap();
            assert!(selected.iter().all(|c| c.plugin_id == "stremio"));
            assert_eq!(selected.len(), 2);
        }
    }
}

#[test]
fn search_still_requires_enabled_profile_assignment_and_capability() {
    let (mut profile, mut connections) = fixture();
    let registry = Registry::builtin();
    connections[0].enabled = false;
    profile.assignments[1]
        .enabled
        .retain(|c| *c != Capability::Search);
    assert!(
        registry
            .connections_for(&profile, &connections, Capability::Search)
            .unwrap()
            .is_empty()
    );
    connections[0].enabled = true;
    assert_eq!(
        registry
            .connections_for(&profile, &connections, Capability::Search)
            .unwrap()
            .iter()
            .map(|c| c.id.as_str())
            .collect::<Vec<_>>(),
        vec!["addon:1"]
    );
}

#[test]
fn search_does_not_cross_account_profile_or_execution_mode() {
    let (profile, connections) = fixture();
    let registry = Registry::builtin();
    for (account, private) in [("other", None), ("account", Some("other-profile"))] {
        let mut scoped = connections.clone();
        scoped[0].account_id = account.into();
        scoped[0].private_profile_id = private.map(str::to_owned);
        assert_eq!(
            registry
                .connections_for(&profile, &scoped, Capability::Search)
                .err(),
            Some(Error::Forbidden)
        );
    }
    let mut local = profile;
    local.mode = ExecutionMode::Local;
    local.browsing_plugin = "stremio".into();
    assert_eq!(
        registry
            .connections_for(&local, &connections, Capability::Search)
            .err(),
        Some(Error::Unavailable)
    );
}

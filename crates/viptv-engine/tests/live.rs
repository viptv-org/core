use viptv_engine::live::*;
#[test]
fn m3u_channels_are_typed_and_private_uris_do_not_cross_public_contract(){
 let base=url::Url::parse("https://provider.example/subscription/list.m3u?token=private").unwrap();let body="#EXTM3U\n#EXTINF:-1 tvg-id=\"news\" tvg-logo=\"https://images.example/news.png\" group-title=\"News\",News TV\n#EXTVLCOPT:http-referrer=https://provider.example/\nhttps://media.example/live.m3u8?token=private\n#EXTINF:-1 tvg-id=\"news\" group-title=\"News\",News TV\nhttps://media.example/backup.m3u8\n";let channels=parse_m3u(body,&base,"m3u:opaque").unwrap();assert_eq!(channels.len(),1);assert_eq!(channels[0].sources.len(),2);assert_eq!(channels[0].channel.card.identity.kind,"live");let public=serde_json::to_string(&channels[0].channel).unwrap();assert!(!public.contains("private"));assert!(!public.contains("media.example"));assert_eq!(channels[0].sources[0].headers["Referer"],"https://provider.example/");assert!(parse_m3u("#EXTM3U\n#EXT-X-TARGETDURATION:6\nsegment.ts",&base,"m3u:opaque").is_err());
}
#[test]
fn xmltv_preserves_timezone_entities_and_rejects_external_entity_documents(){
 let xml=r#"<tv><programme channel="news" start="20261013000000 +0200" stop="20261013013000 +0200"><title>News &amp; weather</title><desc><![CDATA[Actual <guide>]]></desc></programme><programme channel="other" start="20261013000000 +0000" stop="20261013010000 +0000"><title>Other</title></programme></tv>"#;let programs=parse_xmltv(xml,"news","opaque-channel").unwrap();assert_eq!(programs.len(),1);assert_eq!(programs[0].title,"News & weather");assert_eq!(programs[0].end_millis-programs[0].start_millis,90*60*1000);assert_eq!(programs[0].description.as_deref(),Some("Actual <guide>"));assert!(parse_xmltv(r#"<!DOCTYPE tv SYSTEM "file:///private"><tv/>"#,"news","opaque").is_err());assert!(parse_xmltv("<tv><programme>","news","opaque").is_err());
}

#[test]
fn xmltv_naive_times_default_to_utc_and_offsets_stay_absolute(){
 let xml=r#"<tv><programme channel="news" start="20250101120000" stop="20250101130000"><title>Naive noon</title></programme><programme channel="news" start="20250101120000 +0200" stop="20250101130000 +0200"><title>Plus two</title></programme><programme channel="news" start="20250101230000" stop="20250102010000"><title>Midnight crossing</title></programme></tv>"#;
 let programs=parse_xmltv(xml,"news","opaque-channel").unwrap();
 assert_eq!(programs.len(),3);
 let find=|title:&str|programs.iter().find(|p|p.title==title).unwrap();
 let naive=find("Naive noon");
 assert_eq!(naive.start_millis,1735732800000);
 assert_eq!(naive.end_millis,1735736400000);
 let offset=find("Plus two");
 assert_eq!(offset.start_millis,1735725600000);
 assert_eq!(offset.end_millis,1735729200000);
 let midnight=find("Midnight crossing");
 assert_eq!(midnight.start_millis,1735772400000);
 assert_eq!(midnight.end_millis,1735779600000);
}

#[test]
fn xmltv_keeps_title_and_description_text_after_inline_tags(){
 let xml=r#"<tv><programme channel="news" start="20261013000000 +0000" stop="20261013010000 +0000"><title>Foo <b>bar</b> baz</title><desc>Nested <b>bold</b> and <i>italic</i> text</desc></programme></tv>"#;let programs=parse_xmltv(xml,"news","opaque-channel").unwrap();assert_eq!(programs.len(),1);assert_eq!(programs[0].title,"Foo bar baz");assert_eq!(programs[0].description.as_deref(),Some("Nested bold and italic text"));
}

#[test]
fn directory_offsets_do_not_truncate_catalogs_but_pages_remain_bounded() {
    for offset in [10_000,10_040,1_000_000,u32::MAX] {
        assert!(LiveQuery{offset,limit:Some(200),..Default::default()}.validate().is_ok());
    }
    for limit in [0,201,u32::MAX] {
        assert!(LiveQuery{offset:10_040,limit:Some(limit),..Default::default()}.validate().is_err());
    }
    assert!(serde_json::from_str::<LiveQuery>(r#"{"offset":4294967296}"#).is_err());
    assert!(LiveQuery{search:Some("x".repeat(201)),..Default::default()}.validate().is_err());
    for page_size in [0,201] {
        assert!(LiveQuery{page_size:Some(page_size),..Default::default()}.validate().is_err());
    }
    assert!(LiveQuery{offset:0,limit:Some(2),page_size:Some(40),..Default::default()}.validate().is_ok());
    assert!(serde_json::to_value(LiveQuery::default()).unwrap().get("page_size").is_none());
}

#[test]
fn m3u_parses_every_channel_of_a_large_playlist() {
    let base = url::Url::parse("https://provider.example/list.m3u").unwrap();
    let mut body = String::from("#EXTM3U\n");
    for i in 0..20_000 {
        body.push_str(&format!(
            "#EXTINF:-1 tvg-id=\"c{i}\" group-title=\"Group {i}\",Channel {i}\nhttps://media.example/{i}.m3u8?token=private\n"
        ));
    }
    let channels = parse_m3u(&body, &base, "m3u:opaque").unwrap();
    assert_eq!(channels.len(), 20_000);
    assert_eq!(channels[19_999].channel.card.title, "Channel 19999");
}

#[test]
fn xtream_parses_every_stream_of_a_large_feed() {
    let configuration = XtreamConfiguration {
        server_url: "https://provider.example".into(),
        username: "fixture-user".into(),
        password: "fixture-password".into(),
    };
    let values: Vec<serde_json::Value> = (0..20_000)
        .map(|i| {
            serde_json::json!({"stream_id": i, "name": format!("Channel {i}"), "category_id": "news"})
        })
        .collect();
    let raw = serde_json::to_string(&values).unwrap();
    let channels = parse_xtream(&raw, "xtream:opaque", &configuration).unwrap();
    assert_eq!(channels.len(), 20_000);
    assert_eq!(channels[19_999].stream_id.as_deref(), Some("19999"));
}

#[test]
fn channel_numbers_prefer_the_provider_and_fall_back_to_position() {
    assert_eq!(
        channel_numbers([Some(3778), None, Some(7), Some(7), None]),
        vec![3778, 2, 7, 4, 5]
    );
    assert_eq!(channel_numbers([Some(2), None]), vec![2, 3]);
    assert_eq!(channel_numbers([None, Some(1), None, Some(4)]), vec![2, 1, 3, 4]);
    assert_eq!(channel_numbers([Some(3), Some(3), Some(4), None]), vec![3, 2, 4, 5]);
    assert_eq!(provider_channel_number(Some(" 12 ")), Some(12));
    assert_eq!(provider_channel_number(Some("0")), None);
    assert_eq!(provider_channel_number(Some("abc")), None);
    assert_eq!(provider_channel_number(None), None);
}

#[test]
fn xtream_channels_carry_the_provider_number_or_their_position() {
    let configuration = XtreamConfiguration {
        server_url: "https://provider.example".into(),
        username: "fixture-user".into(),
        password: "fixture-password".into(),
    };
    let raw = r#"[{"stream_id":1,"name":"One","num":3778},{"stream_id":2,"name":"Two"},{"stream_id":3,"name":"Three","num":"3778"},{"stream_id":4,"name":"Four","num":"9"}]"#;
    let numbers: Vec<u32> = parse_xtream(raw, "xtream:opaque", &configuration)
        .unwrap()
        .iter()
        .map(|c| c.channel.number)
        .collect();
    assert_eq!(numbers, vec![3778, 2, 3, 9]);
}

#[test]
fn m3u_channels_carry_tvg_chno_or_their_position() {
    let base = url::Url::parse("https://provider.example/list.m3u").unwrap();
    let body = "#EXTM3U\n#EXTINF:-1 tvg-id=\"a\" tvg-chno=\"12\",A\nhttps://media.example/a.m3u8\n#EXTINF:-1 tvg-id=\"b\",B\nhttps://media.example/b.m3u8\n#EXTINF:-1 tvg-id=\"a\" tvg-chno=\"12\",A\nhttps://media.example/a2.m3u8\n#EXTINF:-1 tvg-id=\"c\" tvg-chno=\"12\",C\nhttps://media.example/c.m3u8\n";
    let channels = parse_m3u(body, &base, "m3u:opaque").unwrap();
    let numbers: Vec<u32> = channels.iter().map(|c| c.channel.number).collect();
    assert_eq!(numbers, vec![12, 2, 3]);
    assert_eq!(serde_json::to_value(&channels[0].channel).unwrap()["number"], 12);
}

#[test]
fn live_wire_optional_fields_default_on_legacy_json_and_omit_when_none() {
    let legacy_group: LiveGroup = serde_json::from_str(r#"{"id":"g1","label":"News"}"#).unwrap();
    assert_eq!(legacy_group.hidden, None);
    assert_eq!(legacy_group.is_adult, None);
    assert_eq!(legacy_group.connection_id, None);
    assert_eq!(legacy_group.channel_count, None);
    let group_json = serde_json::to_value(&legacy_group).unwrap();
    for key in ["hidden", "is_adult", "connection_id", "channel_count"] {
        assert!(group_json.get(key).is_none(), "{key}");
    }

    let legacy_page: LivePage = serde_json::from_str(
        r#"{"channels":[],"groups":[],"connections":[],"next_cursor":null,"complete":true,"availability":"Available","reason":null}"#,
    )
    .unwrap();
    assert_eq!(legacy_page.mode, None);
    assert_eq!(legacy_page.lineup_id, None);
    assert_eq!(legacy_page.hidden_group_count, None);
    assert_eq!(legacy_page.adult_filtered, None);
    let page_json = serde_json::to_value(&legacy_page).unwrap();
    for key in ["mode", "lineup_id", "hidden_group_count", "adult_filtered"] {
        assert!(page_json.get(key).is_none(), "{key}");
    }

    let full_page = LivePage {
        channels: vec![LiveChannel {
            id: "ch:1".into(),
            connection_id: "m3u:1".into(),
            card: live_card("ch:1".into(), "News HD".into(), None, "m3u:1".into()),
            group_id: Some("g1".into()),
            group_name: Some("News".into()),
            group_ids: vec!["g1".into()],
            number: 1,
            display_name: Some("News".into()),
            source_count: Some(3),
            health: Some("alive".into()),
            quality_label: Some("1080p".into()),
            epg_source: Some("xmltv".into()),
        }],
        groups: vec![LiveGroup {
            id: "g1".into(),
            label: "News".into(),
            hidden: Some(false),
            is_adult: Some(false),
            connection_id: Some("m3u:1".into()),
            channel_count: Some(42),
        }],
        connections: vec![],
        next_cursor: None,
        complete: true,
        availability: viptv_engine::capabilities::Availability::Available,
        reason: None,
        mode: Some("lineup".into()),
        lineup_id: Some("lineup:main".into()),
        hidden_group_count: Some(2),
        adult_filtered: Some(true),
    };
    let round_tripped: LivePage =
        serde_json::from_str(&serde_json::to_string(&full_page).unwrap()).unwrap();
    assert_eq!(round_tripped.mode.as_deref(), Some("lineup"));
    assert_eq!(round_tripped.lineup_id.as_deref(), Some("lineup:main"));
    assert_eq!(round_tripped.hidden_group_count, Some(2));
    assert_eq!(round_tripped.adult_filtered, Some(true));
    assert_eq!(round_tripped.channels[0].source_count, Some(3));
    assert_eq!(round_tripped.channels[0].health.as_deref(), Some("alive"));
    assert_eq!(
        round_tripped.channels[0].quality_label.as_deref(),
        Some("1080p")
    );
    assert_eq!(
        round_tripped.channels[0].epg_source.as_deref(),
        Some("xmltv")
    );
    assert_eq!(round_tripped.groups[0].hidden, Some(false));
    assert_eq!(round_tripped.groups[0].is_adult, Some(false));
    assert_eq!(
        round_tripped.groups[0].connection_id.as_deref(),
        Some("m3u:1")
    );
    assert_eq!(round_tripped.groups[0].channel_count, Some(42));
}

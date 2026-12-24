use serde_json::{Value, json};
use std::collections::HashMap;
use viptv_provider::discover::{
    DiscoveryPlan, DiscoveryRequest, aggregate_discovery, plan_discovery,
};

const COUNTS: [usize; 4] = [200, 201, 250, 450];

fn plan(supports_skip: bool) -> DiscoveryPlan {
    let extra = if supports_skip {
        json!([{"name":"skip"}])
    } else {
        json!([])
    };
    let manifest = json!({"catalogs":[{"id":"top","type":"movie","extra":extra}]});
    plan_discovery(
        &[(1, "https://addon.example/manifest.json".into(), manifest)],
        &request(None),
    )
    .unwrap()
}

fn request(search: Option<&str>) -> DiscoveryRequest {
    DiscoveryRequest {
        kind: "movie".into(),
        catalog: None,
        addon: None,
        skip: 0,
        search: search.map(str::to_owned),
        genre: None,
        extras: HashMap::new(),
        values: vec![],
    }
}

fn title(number: usize) -> Value {
    json!({"id":format!("tt{number}"),"type":"movie","name":format!("Title {number}")})
}

fn titles(count: usize) -> Vec<Value> {
    (0..count).map(title).collect()
}

fn ids(metas: &[Value]) -> Vec<String> {
    metas
        .iter()
        .map(|meta| meta["id"].as_str().expect("a readable title").to_owned())
        .collect()
}

fn untidy_before_the_cut(count: usize) -> Vec<Value> {
    let mut list = titles(count);
    for (at, entry) in [
        (120, title(7)),
        (40, json!(42)),
        (22, json!("text")),
        (3, title(2)),
        (0, json!(null)),
    ] {
        list.insert(at, entry);
    }
    list
}

fn untidy_after_the_cut(count: usize) -> Vec<Value> {
    let mut list = titles(count);
    list.extend([title(count - 1), json!(null), json!("text")]);
    list.splice(200..200, [title(10), json!(null), title(199)]);
    list
}

fn untidy_on_both_sides(count: usize) -> Vec<Value> {
    let mut list = untidy_after_the_cut(count);
    list.splice(100..100, [json!(null), title(99), json!(42), title(0)]);
    list
}

fn page(list: &[Value], plan: &DiscoveryPlan, skip: usize) -> Value {
    let metas = if plan.pageable {
        list.get(skip..).unwrap_or_default()
    } else {
        list
    };
    aggregate_discovery(&[json!({"metas":metas})], plan, skip).unwrap()
}

fn walk(list: &[Value], plan: &DiscoveryPlan) -> Vec<String> {
    let mut walked = Vec::new();
    let mut skip = 0;
    loop {
        let page = page(list, plan, skip);
        let metas = page["metas"].as_array().unwrap();
        assert!(metas.len() <= 200);
        walked.extend(ids(metas));
        let next = page["next_skip"].as_u64().map(|next| next as usize);
        assert_eq!(page["has_more"], next.is_some());
        let Some(next) = next else {
            return walked;
        };
        assert!(next > skip, "{next} does not move past {skip}");
        skip = next;
    }
}

#[test]
fn walking_the_pages_returns_every_title_once_in_order() {
    let shapes: [(&str, fn(usize) -> Vec<Value>); 4] = [
        ("tidy", titles),
        ("before the cut", untidy_before_the_cut),
        ("after the cut", untidy_after_the_cut),
        ("both sides", untidy_on_both_sides),
    ];
    for supports_skip in [true, false] {
        for (shape, list) in shapes {
            for count in COUNTS {
                assert_eq!(
                    walk(&list(count), &plan(supports_skip)),
                    ids(&titles(count)),
                    "{count} titles, {shape}, skip support: {supports_skip}"
                );
            }
        }
    }
}

#[test]
fn a_cut_page_continues_right_after_its_last_title() {
    for supports_skip in [true, false] {
        let plan = plan(supports_skip);
        for count in [201, 250, 450] {
            let first = page(&titles(count), &plan, 0);
            assert_eq!(first["metas"].as_array().unwrap().len(), 200);
            assert_eq!(first["next_skip"], 200, "{count} {supports_skip}");
            assert_eq!(first["has_more"], true, "{count} {supports_skip}");
        }
        assert_eq!(page(&titles(450), &plan, 200)["next_skip"], 400);
        assert_eq!(
            page(&untidy_before_the_cut(250), &plan, 0)["next_skip"],
            205
        );
        assert_eq!(page(&untidy_after_the_cut(250), &plan, 0)["next_skip"], 203);
    }
}

#[test]
fn a_page_within_the_cap_ends_only_a_catalog_without_skip_support() {
    for list in [titles(200), untidy_after_the_cut(200)] {
        let paged = page(&list, &plan(true), 0);
        assert_eq!(paged["next_skip"], list.len());
        assert_eq!(paged["has_more"], true);
        let whole = page(&list, &plan(false), 0);
        assert_eq!(whole["next_skip"], json!(null));
        assert_eq!(whole["has_more"], false);
    }
    let past_the_end = page(&titles(200), &plan(false), 200);
    assert_eq!(past_the_end["metas"], json!([]));
    assert_eq!(past_the_end["has_more"], false);
}

#[test]
fn a_whole_list_does_not_repeat_a_title_from_an_earlier_page() {
    let mut list = titles(450);
    list.insert(430, title(210));
    list.insert(300, title(5));
    assert_eq!(walk(&list, &plan(false)), ids(&titles(450)));
}

#[test]
fn a_cut_search_over_several_catalogs_has_no_next_page() {
    let catalogs: Vec<_> = (0..3)
        .map(|id| json!({"id":format!("c{id}"),"type":"movie","extra":[{"name":"search"},{"name":"skip"}]}))
        .collect();
    let plan = plan_discovery(
        &[(
            1,
            "https://addon.example/manifest.json".into(),
            json!({"catalogs":catalogs}),
        )],
        &request(Some("x")),
    )
    .unwrap();
    let all = titles(450);
    let responses: Vec<_> = all
        .chunks(150)
        .map(|metas| json!({"metas":metas}))
        .collect();
    let found = aggregate_discovery(&responses, &plan, 0).unwrap();
    assert_eq!(ids(found["metas"].as_array().unwrap()), ids(&all[..200]));
    assert_eq!(found["has_more"], false);
    assert_eq!(found["next_skip"], json!(null));
}

#[test]
fn no_page_continues_past_the_highest_skip_a_request_may_carry() {
    for supports_skip in [true, false] {
        let plan = plan(supports_skip);
        let list = titles(10_300);
        assert_eq!(page(&list, &plan, 9_800)["next_skip"], 10_000);
        let last = page(&list, &plan, 9_801);
        assert_eq!(last["next_skip"], json!(null));
        assert_eq!(last["has_more"], false);
    }
}

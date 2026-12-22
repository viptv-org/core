//! SRC-BEST-MATCH-001 normalized release facts from realistic add-on streams.
use serde_json::{Value, json};
use viptv_engine::stremio::{
    ReleaseFacts, read_streams, source_audio_languages, source_release_facts, stream_delivery,
};

fn facts(source: Value) -> ReleaseFacts {
    source_release_facts(&source)
}
fn strings(values: &[&str]) -> Vec<String> {
    values.iter().map(|v| (*v).to_owned()).collect()
}
#[track_caller]
fn expect(
    source: Value,
    release_type: Option<&str>,
    three_d: bool,
    dynamic_range: &[&str],
    audio_flags: &[&str],
    languages: &[&str],
) {
    let actual = facts(source.clone());
    assert_eq!(actual.release_type.as_deref(), release_type, "{source}");
    assert_eq!(actual.three_d, three_d, "{source}");
    assert_eq!(actual.dynamic_range, strings(dynamic_range), "{source}");
    assert_eq!(actual.audio_flags, strings(audio_flags), "{source}");
    assert_eq!(
        source_audio_languages(&source),
        strings(languages),
        "{source}"
    );
}

#[test]
fn movie_and_series_release_types_follow_ptt_precedence() {
    expect(
        json!({"name":"Provider\n4K","behaviorHints":{"filename":"Dune.Part.Two.2024.2160p.MAX.WEB-DL.DDP5.1.Atmos.DV.HDR10.H.265-FLUX.mkv"}}),
        Some("web_dl"),
        false,
        &["dv", "hdr10"],
        &[],
        &[],
    );
    expect(
        json!({"title":"Oppenheimer.2023.2160p.UHD.BluRay.REMUX.DV.HDR.HEVC.TrueHD.Atmos.7.1-FraMeSToR"}),
        Some("remux"),
        false,
        &["dv", "hdr"],
        &[],
        &[],
    );
    expect(
        json!({"title":"Interstellar 2014 1080p BDRemux AVC DTS-HD MA 5.1"}),
        Some("remux"),
        false,
        &[],
        &[],
        &[],
    );
    expect(
        json!({"title":"Avatar.2009.1080p.3D.BluRay.Half-SBS.x264.DTS-HD.MA.5.1-FGT"}),
        Some("bluray"),
        true,
        &[],
        &[],
        &[],
    );
    expect(
        json!({"title":"Avatar 2009 1080p BluRay H-OU"}),
        Some("bluray"),
        true,
        &[],
        &[],
        &[],
    );
    expect(
        json!({"title":"Arrival.2016.1080p.BDRip.x265-GRP"}),
        Some("bluray"),
        false,
        &[],
        &[],
        &[],
    );
    expect(
        json!({"title":"Arrival.2016.720p.BRRip.x264-GRP"}),
        Some("bluray"),
        false,
        &[],
        &[],
        &[],
    );
    expect(
        json!({"title":"The.Bear.S03.COMPLETE.1080p.HULU.WEBRip.x265.10bit-Silence"}),
        Some("webrip"),
        false,
        &[],
        &[],
        &[],
    );
    expect(
        json!({"title":"Severance.S02E01.1080p.WEB.h264-ETHEL"}),
        Some("web_dl"),
        false,
        &[],
        &[],
        &[],
    );
    expect(
        json!({"title":"Show.S01E01.1080p.AMZN.WEBDL.DDP5.1.H.264"}),
        Some("web_dl"),
        false,
        &[],
        &[],
        &[],
    );
    expect(
        json!({"title":"Jeopardy.2024.10.21.720p.HDTV.x264-NTb"}),
        Some("hdtv"),
        false,
        &[],
        &[],
        &[],
    );
    expect(
        json!({"title":"Match.of.the.Day.2024.PDTV.x264"}),
        Some("hdtv"),
        false,
        &[],
        &[],
        &[],
    );
    expect(
        json!({"title":"Friends.S01.DVDRip.XviD-SAiNTS"}),
        Some("dvd"),
        false,
        &[],
        &[],
        &[],
    );
    expect(
        json!({"title":"Old.Movie.1985.DVD5.PAL"}),
        Some("dvd"),
        false,
        &[],
        &[],
        &[],
    );
    // HDRip is a rip, not high dynamic range; DVD is not Dolby Vision.
    expect(
        json!({"title":"Movie.2023.HDRip.XviD.AC3-EVO"}),
        Some("other_rip"),
        false,
        &[],
        &[],
        &[],
    );
    expect(
        json!({"title":"Movie.2019.DVDRip.x264"}),
        Some("dvd"),
        false,
        &[],
        &[],
        &[],
    );
    expect(
        json!({"title":"Movie 2023 1080p"}),
        None,
        false,
        &[],
        &[],
        &[],
    );
}

#[test]
fn camera_releases_and_their_false_positives() {
    for title in [
        "Deadpool.and.Wolverine.2024.1080p.CAM.x264-Will1869",
        "Movie 2024 HDCAM x264",
        "Movie.2024.1080p.HDTS.x264",
        "Movie.2024.TS.x264-GRP",
        "Movie.2024.TELESYNC.x264",
        "Movie.2024.HDTC.x264",
        "Movie.2024.DVDScr.XviD",
        "Movie.2024.SCREENER.x264",
        "Movie.2024.R5.LiNE.XviD",
    ] {
        assert_eq!(
            facts(json!({"title":title})).release_type.as_deref(),
            Some("cam"),
            "{title}"
        );
    }
    // Torrentio puts the camera source in its quality label.
    let torrentio = json!({"name":"Torrentio\nTeleSync","title":"Movie.2024.1080p.x264-GRP\n👤 120 💾 1.4 GB ⚙️ 1337x"});
    assert_eq!(facts(torrentio).release_type.as_deref(), Some("cam"));
    for title in [
        "Cam.2018.1080p.WEB-DL.x264",
        "Movie.2024.1080p.WEB-DL.DTS.x264",
        "Recording.2024.1080p.WEB.ts",
        "Movie.2024.1080p.WEB.TS",
    ] {
        assert_ne!(
            facts(json!({"title":title})).release_type.as_deref(),
            Some("cam"),
            "{title}"
        );
    }
}

#[test]
fn torrentio_name_title_pairs() {
    let source = json!({
        "name":"Torrentio\n4k DV | HDR10+ | HDR",
        "title":"The.Last.of.Us.S02E01.2160p.MAX.WEB-DL.DDP5.1.Atmos.DV.HDR10Plus.H.265-FLUX\n👤 42 💾 7.1 GB ⚙️ ThePirateBay\nDual Audio / 🇬🇧",
        "infoHash":"0123456789abcdef0123456789abcdef01234567",
        "behaviorHints":{"bingeGroup":"torrentio|4k|DV|HDR10+|HDR|WEB-DL"}
    });
    let actual = facts(source.clone());
    assert_eq!(actual.release_type.as_deref(), Some("web_dl"));
    assert_eq!(actual.dynamic_range, strings(&["dv", "hdr10_plus", "hdr"]));
    assert_eq!(actual.audio_flags, strings(&["dual"]));
    assert_eq!(actual.seeders, Some(42));
    assert_eq!(source_audio_languages(&source), strings(&["en"]));
    assert_eq!(stream_delivery(&source), "torrent");

    // Torrentio hides English when it is the only language: unmarked.
    let unmarked = json!({"name":"Torrentio\n1080p","title":"Movie.2023.1080p.WEB-DL.x264-GRP\n👤 9 💾 2.1 GB ⚙️ YTS"});
    let actual = facts(unmarked.clone());
    assert_eq!((actual.audio_flags.len(), actual.seeders), (0, Some(9)));
    assert!(source_audio_languages(&unmarked).is_empty());

    expect(
        json!({"name":"Torrentio\n1080p","title":"Movie.2023.MULTi.1080p.WEB.H264-GRP\n👤 3 💾 2.8 GB ⚙️ Torrent9\nMulti Audio / 🇫🇷"}),
        Some("web_dl"),
        false,
        &[],
        &["multi"],
        &["fr"],
    );
    expect(
        json!({"name":"Torrentio\n1080p","title":"Movie.2023.FRENCH.1080p.WEB.H264-GRP\n👤 3 💾 2.8 GB ⚙️ Torrent9\n🇫🇷"}),
        Some("web_dl"),
        false,
        &[],
        &[],
        &["fr"],
    );
    // Anime: Japanese removed, `Dubbed` added for every dual-audio release.
    expect(
        json!({"name":"Torrentio\n1080p","title":"[Judas] Jujutsu Kaisen (Season 2) [1080p][HEVC x265 10bit][Dual-Audio][Multi-Subs]\n👤 88 💾 9 GB ⚙️ Nyaa\nDubbed / Multi Subs / Dual Audio"}),
        None,
        false,
        &[],
        &["dual", "dubbed"],
        &[],
    );
    // Torrentio's `Multi Subs` line lists subtitle languages, never audio.
    expect(
        json!({"name":"Torrentio\n1080p","title":"Show.S01E01.1080p.WEB.h264-GRP\n👤 5 💾 1 GB ⚙️ EZTV\nMulti Subs / 🇬🇧"}),
        Some("web_dl"),
        false,
        &[],
        &[],
        &[],
    );
    expect(
        json!({"name":"Torrentio\n1080p","title":"Show.S01E01.1080p.WEB.h264-GRP\n👤 5 💾 1 GB ⚙️ EZTV\nMulti Subs"}),
        Some("web_dl"),
        false,
        &[],
        &[],
        &[],
    );
    // VOSTFR is French subtitles; PTT (and Torrentio's 🇫🇷) list it as French.
    let vostfr = json!({"name":"Torrentio\n1080p","title":"Movie.2023.VOSTFR.1080p.WEB.H264-GRP\n👤 7 💾 1 GB ⚙️ YggTorrent\n🇫🇷"});
    expect(vostfr.clone(), Some("web_dl"), false, &[], &[], &[]);
    assert_eq!(facts(vostfr).seeders, Some(7));
    expect(
        json!({"title":"Movie.2023.MULTi.VFF.VOSTFR.1080p.BluRay.x264\nMulti Audio / 🇫🇷"}),
        Some("bluray"),
        false,
        &[],
        &["multi"],
        &["fr"],
    );
    expect(
        json!({"name":"Torrentio\n1080p 3D","title":"Movie.2012.1080p.BluRay.x264"}),
        Some("bluray"),
        true,
        &[],
        &[],
        &[],
    );
}

#[test]
fn anime_audio_markers_are_flags_not_languages() {
    // SubsPlease/Erai-raws style subtitle-only releases carry no audio evidence.
    expect(
        json!({"title":"[SubsPlease] Sousou no Frieren - 28 (1080p) [ABCD1234].mkv"}),
        None,
        false,
        &[],
        &[],
        &[],
    );
    expect(
        json!({"title":"[Erai-raws] Kusuriya no Hitorigoto 2nd Season - 01 [1080p CR WEB-DL AVC AAC][MultiSub][ABCDEF12]"}),
        Some("web_dl"),
        false,
        &[],
        &[],
        &[],
    );
    expect(
        json!({"title":"[Erai-raws] Show - 01 [1080p][Multiple Subtitle]"}),
        None,
        false,
        &[],
        &[],
        &[],
    );
    expect(
        json!({"title":"Spy x Family S01 1080p BluRay 10-Bit [Dual Audio] FLAC2.0 x265-YURASUKA"}),
        Some("bluray"),
        false,
        &[],
        &["dual"],
        &[],
    );
    expect(
        json!({"title":"Cowboy Bebop (1998) (Dual Audio) [1080p]"}),
        None,
        false,
        &[],
        &["dual"],
        &[],
    );
    expect(
        json!({"title":"Show S01 1080p Dual-Subs"}),
        None,
        false,
        &[],
        &[],
        &[],
    );
    expect(
        json!({"title":"Show S01 1080p Tri Audio WEB-DL"}),
        Some("web_dl"),
        false,
        &[],
        &["multi"],
        &[],
    );
    expect(
        json!({"title":"Demon Slayer S04E01 1080p CR WEB-DL AAC2.0 H 264 English Dub"}),
        Some("web_dl"),
        false,
        &[],
        &["dubbed"],
        &["en"],
    );
    expect(
        json!({"title":"Naruto Shippuden 001 Dublado 720p"}),
        None,
        false,
        &[],
        &["dubbed"],
        &[],
    );
    expect(
        json!({"title":"Movie 2023 1080p WEBRip DUBBED x264"}),
        Some("webrip"),
        false,
        &[],
        &["dubbed"],
        &[],
    );
    // Subtitled/hardsub markers are never audio evidence.
    expect(
        json!({"title":"Movie 2023 1080p WEBRip HC Subbed"}),
        Some("webrip"),
        false,
        &[],
        &[],
        &[],
    );
}

#[test]
fn markerless_and_mixed_flag_lines_are_not_audio() {
    // A remux of a Japanese film: the 🇬🇧 / 🇨🇳 line Torrentio appends lists
    // subtitle languages, not audio. Only the JAPANESE release word is audio.
    expect(
        json!({"name":"Torrentio\n4k","title":"Your.Name.2016.JAPANESE.2160p.BluRay.HEVC.DTS-HD.MA.5.1-TASTED\n👤 62 💾 61.23 GB ⚙️ Site\n🇬🇧 / 🇨🇳"}),
        Some("bluray"),
        false,
        &[],
        &[],
        &["ja"],
    );
    // A line mixing audio and subtitle markers leaves every flag ambiguous.
    expect(
        json!({"name":"Torrentio\n4k","title":"[ToonsHub] Solo Leveling S01E01 2160p WEB-DL x264 (Multi-Audio Multi-Subs)\n👤 29 💾 1.51 GB ⚙️ Site\nDubbed / Multi Audio / Multi Subs / 🇬🇧 / 🇮🇹 / 🇵🇹 / 🇪🇸 / 🇰🇷 / 🇫🇷 / 🇩🇪 / 🇮🇳","behaviorHints":{"filename":"Solo.Leveling.S01E01.Im.Used.to.It.2160p.CR.WEB-DL.MULTi.AAC.2.0.x264.MSubs-ToonsHub.mkv"}}),
        Some("web_dl"),
        false,
        &[],
        &["multi", "dubbed"],
        &[],
    );
    // A markerless single flag stays unknown rather than claiming a language.
    expect(
        json!({"name":"Torrentio","title":"Show.S01E01.1080p.WEB.h264-GRP\n👤 5 💾 1 GB ⚙️ Site\n🇫🇷"}),
        Some("web_dl"),
        false,
        &[],
        &[],
        &[],
    );
}

#[test]
fn declared_fields_win_and_invalid_declarations_fall_back() {
    let declared = json!({
        "title":"Movie.2024.CAM.HDR.x264",
        "release_type":"remux","three_d":false,
        "dynamic_range":["hdr10","dv","hdr10"],"audio_flags":["dubbed"],"seeders":12
    });
    let actual = facts(declared);
    assert_eq!(actual.release_type.as_deref(), Some("remux"));
    assert_eq!(actual.dynamic_range, strings(&["dv", "hdr10"]));
    assert_eq!(actual.audio_flags, strings(&["dubbed"]));
    assert_eq!(actual.seeders, Some(12));
    let invalid = json!({"title":"Movie.2024.1080p.WEBRip.HDR.Dual.Audio","release_type":"vhs","dynamic_range":["sdr"],"audio_flags":"dual"});
    let actual = facts(invalid);
    assert_eq!(actual.release_type.as_deref(), Some("webrip"));
    assert_eq!(actual.dynamic_range, strings(&["hdr"]));
    assert_eq!(actual.audio_flags, strings(&["dual"]));
    assert_eq!(actual.seeders, None);
}

#[test]
fn delivery_comes_from_transport_and_reaches_native_streams() {
    assert_eq!(
        stream_delivery(&json!({"url":"https://media.example/a.mkv","title":"magnet torrent"})),
        "direct"
    );
    assert_eq!(
        stream_delivery(
            &json!({"url":"magnet:?xt=urn:btih:0123456789abcdef0123456789abcdef01234567"})
        ),
        "torrent"
    );
    assert_eq!(
        stream_delivery(&json!({"url":"https://tracker.example/file.torrent?x=1"})),
        "torrent"
    );
    let raw = json!({"streams":[{"url":"https://media.example/a.mkv","name":"Debrid\n4K","title":"Movie.2024.2160p.WEB-DL.DV.Dual.Audio\n👤 4"}]});
    let stream = &read_streams(&raw.to_string()).unwrap()[0];
    assert_eq!(stream.delivery, "direct");
    assert_eq!(stream.release_facts.release_type.as_deref(), Some("web_dl"));
    assert_eq!(stream.release_facts.dynamic_range, strings(&["dv"]));
    assert_eq!(stream.release_facts.audio_flags, strings(&["dual"]));
    assert_eq!(stream.release_facts.seeders, Some(4));
}

#[test]
fn dolby_vision_base_layer_codec_and_binge_group() {
    // Torrentio-style DV-only release: profile 5, no HDR10 base layer.
    let dv_only = facts(json!({"title":"Show.S01E02.2160p.WEB-DL.DV.H.265-GRP"}));
    assert_eq!(dv_only.dv_base_layer.as_deref(), Some("none"));
    assert_eq!(dv_only.video_codec.as_deref(), Some("hevc"));
    let dv_hdr10 = facts(
        json!({"name":"Provider","behaviorHints":{"filename":"Dune.Part.Two.2024.2160p.MAX.WEB-DL.DDP5.1.Atmos.DV.HDR10.H.265-FLUX.mkv"}}),
    );
    assert_eq!(dv_hdr10.dv_base_layer.as_deref(), Some("hdr10"));
    let dv_sdr = facts(json!({"title":"Movie.2024.1080p.WEB-DL.DV.SDR.H.264-GRP"}));
    assert_eq!(dv_sdr.dv_base_layer.as_deref(), Some("sdr"));
    assert_eq!(dv_sdr.video_codec.as_deref(), Some("avc"));
    // A non-Dolby-Vision row has no base layer to report.
    let hdr10 = facts(json!({"title":"Movie.2024.2160p.HDR10.HEVC-GRP"}));
    assert_eq!(hdr10.dv_base_layer, None);
    assert_eq!(hdr10.video_codec.as_deref(), Some("hevc"));
    let av1 = facts(json!({"title":"Movie.2024.1080p.WEB-DL.AV1-GRP"}));
    assert_eq!(av1.video_codec.as_deref(), Some("av1"));
}

#[test]
fn declared_facts_and_binge_group_win_and_stay_bounded() {
    let declared = facts(json!({
        "title":"Show.S01E03.1080p.WEB-DL.AV1-GRP",
        "video_codec":"VP9",
        "dv_base_layer":"hdr10",
        "behaviorHints":{"bingeGroup":"netflix"}
    }));
    assert_eq!(declared.video_codec.as_deref(), Some("vp9"));
    assert_eq!(declared.dv_base_layer.as_deref(), Some("hdr10"));
    assert_eq!(declared.binge_group.as_deref(), Some("netflix"));
    // A group is add-on data only, never parsed from the release name.
    let text = facts(json!({"title":"Show.S01E04.1080p.WEB-DL.bingeGroup=g1"}));
    assert_eq!(text.binge_group, None);
    let empty = facts(json!({"behaviorHints":{"bingeGroup":"  "}}));
    assert_eq!(empty.binge_group, None);
    let oversized = facts(json!({"behaviorHints":{"bingeGroup":"g".repeat(129)}}));
    assert_eq!(oversized.binge_group, None);
    // An unknown declared codec falls back to the release name.
    let fallback = facts(json!({"title":"Movie.2024.1080p.x265-GRP","video_codec":"unknown"}));
    assert_eq!(fallback.video_codec.as_deref(), Some("hevc"));
}

// The row prints a Dubbed chip from `audio_flags`, so only an explicit dub
// marker may set it: `DUAL` and `MULTI` count audio tracks.
#[test]
fn dub_markers_set_dubbed_and_dual_or_multi_never_do() {
    for (line, expected) in [
        ("Movie.2024.1080p.BluRay.x264.DUAL.5.1-GRP", &["dual"][..]),
        ("The Movie (1994) 1080p BluRay [Dual Audio] [ENG HINDI] ESubs", &["dual"][..]),
        ("Cowboy Bebop (1998) (Dual Audio) [1080p]", &["dual"][..]),
        ("Show.S01E01.1080p.WEB.h264-GRP\nMulti Subs / 🇬🇧", &[][..]),
        ("Show.S01E01.1080p.WEB.h264-GRP\nDual Subs", &[][..]),
        ("Game of Thrones - Integrale MULTI HDTV 2160p x265", &["multi"][..]),
        ("Show.S01E01.1080p.BluRay.MULTi.DTS-HD.Master.H264-GRP", &["multi"][..]),
        ("[Salieri] Show S1 BD (1080p) (HDR) [Dual Audio]", &["dual"][..]),
        ("[Hybrid] Dub + Original (Eng)+ Sub (Rus Eng)", &["dubbed"][..]),
        ("Show.S01E01.1080p.BDRip.Dub-GRP", &["dubbed"][..]),
        ("Show 1994 1080p [Dubbed]", &["dubbed"][..]),
        ("Show 1994 1080p DUBLADO", &["dubbed"][..]),
        ("Paczka filmow | Dubbing Lektor", &["dubbed"][..]),
        ("[Dubs-Empire] Show (2020) S01 [2160p][Multi-Dub][Multi-Sub]", &["multi", "dubbed"][..]),
        ("Show.S01E01.720p.WEB-DL.Tamil.Dub.Dual-Audio.x264", &["dual", "dubbed"][..]),
        ("Show.S01E01.1080p.BluRay\nDubbed / Multi Audio / Multi Subs", &["multi", "dubbed"][..]),
        ("Show.S01E01.1080p.BluRay\nDubbed / Dual Audio", &["dual", "dubbed"][..]),
    ] {
        assert_eq!(facts(json!({"title":line})).audio_flags, strings(expected), "{line}");
    }
}

// Real public add-on responses: the flags the app's Dubbed chip reads.
#[test]
fn captured_addon_responses_report_the_dub_marker_they_write() {
    let corpus: Value = serde_json::from_str(include_str!("../../../tests/source-audio-markers-captured.json"))
        .expect("captured audio marker corpus");
    for row in corpus["rows"].as_array().expect("rows") {
        let expected: Vec<String> = row["expect"]["audio_flags"]
            .as_array()
            .expect("audio_flags")
            .iter()
            .filter_map(|v| v.as_str().map(str::to_owned))
            .collect();
        assert_eq!(
            facts(row["stream"].clone()).audio_flags,
            expected,
            "{}",
            row["id"]
        );
    }
}

#[test]
fn debrid_cache_markers_containers_audio_codecs_ten_bit_and_size_bytes() {
    for name in [
        "[RD+] Torrentio\n4K",
        "[TB+] Comet\n1080p",
        "[AD+] MediaFusion",
        "[PM+] Jackettio",
        "[DL+] Annatar",
        "[ED+] EasyDebrid",
        "[OC+] Offcloud",
        "Torrentio ⚡\n4K",
    ] {
        let f = facts(json!({
            "name": name,
            "title": "Movie.2024.2160p.WEB-DL.DDP5.1.Atmos.H.265-FLUX.mkv\n👤 42 💾 14.2 GB ⚙️ Site"
        }));
        assert_eq!(f.debrid_cached, Some(true), "{name}");
        assert_eq!(f.container.as_deref(), Some("mkv"));
        assert_eq!(f.audio_codecs, strings(&["eac3"]));
        assert_eq!(f.size_bytes, Some((14.2_f64 * 1024.0 * 1024.0 * 1024.0).round() as u64));
    }
    for name in [
        "[RD download] Torrentio\n4K",
        "[TB download] Comet\n1080p",
        "[AD download] MediaFusion",
        "[PM download] Jackettio",
        "[DL download] Annatar",
        "[ED download] EasyDebrid",
        "[Uncached] Debrid",
        "Torrentio ⏳\n4K",
        "[RD⬇️] Comet 2160p",
        "[TB⬇] Comet 1080p",
        "Comet | ⬇️ Not Cached",
    ] {
        let f = facts(json!({
            "name": name,
            "title": "Movie.2024.1080p.WEB-DL.AAC2.0.H264.mp4\n👤 10 💾 1.45 GiB ⚙️ Site"
        }));
        assert_eq!(f.debrid_cached, Some(false), "{name}");
        assert_eq!(f.container.as_deref(), Some("mp4"));
        assert_eq!(f.audio_codecs, strings(&["aac"]));
        assert_eq!(f.size_bytes, Some((1.45_f64 * 1024.0 * 1024.0 * 1024.0).round() as u64));
    }
    let unmarked = facts(json!({
        "name": "Torrentio\n1080p",
        "title": "Anime.01.1080p.Hi10P.x264.DTS-HD.MA.TrueHD.DD5.1.FLAC.Opus.MP3\n💾 850 MB",
        "source_container": "mkv",
        "behaviorHints": {"notWebReady": true}
    }));
    assert_eq!(unmarked.debrid_cached, None);
    let download_count = facts(json!({
        "name": "Direct\n1080p",
        "title": "Movie.2024.1080p.WEB-DL.mkv\n⬇️ 1240 💾 2.1 GB"
    }));
    assert_eq!(download_count.debrid_cached, None);
    assert!(unmarked.video_ten_bit);
    assert_eq!(unmarked.not_web_ready, Some(true));
    assert_eq!(unmarked.container.as_deref(), Some("mkv"));
    assert_eq!(
        unmarked.audio_codecs,
        strings(&["dts", "truehd", "ac3", "flac", "opus", "mp3"])
    );
    assert_eq!(unmarked.size_bytes, Some(850 * 1024 * 1024));
}

#[test]
fn derived_base_layer_distinguishes_profile_5_from_profile_7_8_remux_and_cross_line_hdr() {
    // Explicit Profile 5 with no HDR10 -> "none"
    let p5 = facts(json!({
        "name": "Torrentio\n4K DV",
        "title": "Show.S01E01.2160p.ATVP.WEB-DL.DV.P5.DDP5.1.H.265-FLUX.mkv"
    }));
    assert_eq!(p5.dv_base_layer.as_deref(), Some("none"));

    // Profile 8.1 -> "hdr10"
    let p8 = facts(json!({
        "name": "Torrentio\n4K DV",
        "title": "Movie.2024.2160p.WEB-DL.DoVi.P8.1.HEVC-GRP.mkv"
    }));
    assert_eq!(p8.dv_base_layer.as_deref(), Some("hdr10"));

    // Profile 7 / BluRay REMUX with DV on name line only -> "hdr10"
    let remux = facts(json!({
        "name": "Torrentio\n4K DV",
        "title": "Movie.2024.2160p.UHD.BluRay.REMUX.HEVC.TrueHD-FraMeSToR.mkv"
    }));
    assert_eq!(remux.dv_base_layer.as_deref(), Some("hdr10"));

    // DV on name line, HDR10 on title line -> "hdr10"
    let cross_line = facts(json!({
        "name": "Torrentio\n4K DV",
        "title": "Movie.2024.2160p.WEB-DL.HDR10.H.265-GRP.mkv"
    }));
    assert_eq!(cross_line.dv_base_layer.as_deref(), Some("hdr10"));
}

#[test]
fn audio_codecs_glued_to_counts_or_channels_and_on_stats_lines_are_read() {
    for (title, expected) in [
        ("Movie 2019 BDRemux 1080p AVC 2xFLAC Dual Audio", &["flac"][..]),
        ("Movie.2019.1080p.BluRay.Remux.AVC.FLAC2.0x2-GRP.mkv", &["flac"]),
        ("Movie.2019.1080p.BluRay.Remux.AVC.FLACx2-GRP.mkv", &["flac"]),
        ("Movie.2019.1080p.BluRay.REMUX.AVC.TrueHD7.1.Atmos-GRP", &["truehd"]),
        ("Movie.2019.1080p.WEB-DL.AVC.Opus5.1-GRP", &["opus"]),
        ("Movie.2019.2160p.WEB-DL.DDP5.1Atmos.HEVC-GRP", &["eac3"]),
        ("Movie.2019.1080p.BluRay.x264.DTS5.1-GRP", &["dts"]),
        ("Movie (2019)\n🎞️ BluRay REMUX | 🎧 FLAC 2.0 | 💾 6.5 GB", &["flac"]),
        ("Movie.2019.1080p.WEB-DL.x264-GRP\n👤 12 💾 6.5 GB ⚙️ ThePirateBay", &[]),
    ] {
        let f = facts(json!({"name": "TorBox\n1080p", "title": title}));
        assert_eq!(f.audio_codecs, strings(expected), "{title}");
    }
    let stats = facts(json!({"name": "Torrentio\n1080p", "title": "Movie.2019.1080p.WEB-DL.x264-GRP\n👤 12 💾 6.5 GB ⚙️ RARBG 2160p REMUX"}));
    assert_eq!(stats.release_type.as_deref(), Some("web_dl"));
}

#[test]
fn release_names_that_name_every_subtitle_language_list_them() {
    for (title, expected) in [
        ("[Group][Show][11][1080p][简日双语]", &["zh", "ja"][..]),
        ("[Group][Show][11][1080p][繁日雙語]", &["zh", "ja"]),
        ("[DBD-Raws][4K_HDR][Film][2160P][简繁日双语外挂][FLAC][MKV]", &["zh", "ja"]),
        ("Film.2024.1080p.BluRay.中英字幕.x264", &["zh", "en"]),
        ("Film.2024.1080p.国语中字.x264", &["zh"]),
        ("[Group][Show][11][繁體][1080p]", &["zh"]),
        ("[Group][Show][11][简][1080p]", &["zh"]),
        ("[Group] Show - 11 [WEB-DL][CHT][1080p][AVC AAC]", &["zh"]),
        ("[Group] Show - 11 [1080p][CHT][CHS]", &["zh"]),
        ("[Group][Show][11][1080p][JPSC].mp4", &["ja", "zh"]),
        ("[Group][Show][11][1080p][JPTC].mp4", &["ja", "zh"]),
        ("[Group][Show][11][BIG5][720P]", &["zh"]),
        ("[Group][Show][11][GB][720P]", &["zh"]),
        ("[Group][Show][11][GB_JP][1080P]", &["ja", "zh"]),
        ("Film.2024.1080p.CHS&ENG.x264", &["en", "zh"]),
        ("[Group] Show - 11 (Baha 1920x1080 AVC AAC MP4)", &["zh"]),
        ("[Group] Dan Da Dan - 11 [1080p][CHS]", &["zh"]),
        ("The Show S01E11 SUBFRENCH 1080p WEB-DL x264-GRP", &["fr"]),
        ("The Show S01E11 1080p WEB x264 VOSTFR", &["fr"]),
        ("Dan Da Dan S01E11 VOSTFR 1080p", &["fr"]),
        ("Film 2024 1080p WEBRip KORSUB", &["ko"]),
        ("Film 2024 1080p WEB-DL x264 ESubs", &["en"]),
        ("Film.2024.JAP.SUB.ITA.1080p", &["it"]),
        ("Film.2024.iTA.ENG.AC3.SUB.iTA.ENG.1080p", &["it", "en"]),
        ("Film 2024 1080p English Subbed", &["en"]),
    ] {
        let actual = facts(json!({"name": "Addon\n1080p", "title": title})).subtitle_languages;
        let mut expected = strings(expected);
        let mut actual_sorted = actual.clone();
        expected.sort();
        actual_sorted.sort();
        assert_eq!(actual_sorted, expected, "{title}: {actual:?}");
    }
}

#[test]
fn subtitle_languages_stay_unknown_without_a_complete_list() {
    for title in [
        "[SubsPlease] Show - 11 (1080p).mkv",
        "[Group] Show - 11 [1080p][MultiSub]\n👤 349 💾 1.36 GB ⚙️ Site\nMulti Subs / 🇬🇧 / 🇷🇺",
        "Show S01E11 1080p\nMulti Subs / 🇫🇷",
        "Show S01E11 1080p WEB H264-GRP\n🇮🇹 / 🇩🇪",
        "Show S01E11 1080p WEB H264-GRP\n🇨🇳",
        "[Group] Show - 11 [1080p][CHS][Multi-Subs]",
        "[Group][Show][11][双语][1080p]",
        "[Group][Show][11][简体双语][1080p]",
        "[黒ネズミたち] 世界最強的魔女 / Show - 11 (B-Global 1920x1080 HEVC AAC MKV)",
        "繁花 Blossoms Shanghai S01E11 1080p",
        "简爱 Jane Eyre 2011 1080p",
        "Film 2024 1080p [1.5GB]",
        "Film 2024 1080p [6 44GB]",
        "Film 2024 1080p 1.34 GB JPN",
        "Ghosts (GB) S01E01 1080p",
        "Baha Men Live 2001 1080p",
        "Film.2024.ENG.AC3.SUB.ITA.1080p",
        "Film.2024.ENG.SUB.ITA.1080p",
        "Show 11 Japanese Subbed 1080p",
        "Show 11 Korean Subbed 1080p",
        "Show 11 (JAP+Sub) 1080p",
        "Film 2024 TRUEFRENCH SUBFORCED 1080p",
        "Subarashii Show 11 1080p",
    ] {
        let actual = facts(json!({"name": "Addon\n1080p", "title": title})).subtitle_languages;
        assert!(actual.is_empty(), "{title}: {actual:?}");
    }
}

#[test]
fn declared_and_attached_subtitles_complete_the_release_name() {
    let name = "Show S01E11 VOSTFR 1080p";
    let declared = facts(json!({"title": name, "subtitle_languages": ["eng", "English", "pt-BR"]}));
    assert_eq!(declared.subtitle_languages, strings(&["en", "pt-BR"]));
    let attached = facts(json!({"title": name, "subtitles": [{"lang": "eng", "url": "x"}]}));
    assert_eq!(attached.subtitle_languages, strings(&["fr", "en"]));
    let unnamed = facts(json!({"title": "Show S01E11", "subtitles": [{"lang": "ara"}]}));
    assert!(unnamed.subtitle_languages.is_empty());
}

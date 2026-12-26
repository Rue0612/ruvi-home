//! Reading `[plugin.ruvi-home.config]`.

use serde_json::json;

use super::*;

#[test]
fn an_empty_table_gives_the_brand_guide_timings() {
    let (config, problem) = Config::from_value(&json!({}));
    assert_eq!(problem, None);
    assert_eq!(config, Config::default());
    assert_eq!((config.type_ms, config.blink_ms), (140, 600));
    assert_eq!(
        config.hints,
        [
            "picker.files",
            "picker.grep",
            "file_tree.toggle",
            "edit",
            "help",
            "Packages",
            "Harness",
            "Mcp",
            "q",
        ]
    );
    assert!(config.tagline);
    assert!(config.animate);
    assert!(!config.reduced_motion);
}

#[test]
fn keys_override_the_defaults() {
    let (config, problem) = Config::from_value(&json!({
        "tagline": false, "type_ms": 80, "blinks": 0, "tagline_style": "accent",
        "blink_ms": 167, "animate": false, "reduced_motion": true
    }));
    assert_eq!(problem, None);
    assert!(!config.tagline);
    assert!(!config.animate);
    assert!(config.reduced_motion);
    assert_eq!(
        (config.type_ms, config.blink_ms, config.blinks),
        (80, 167, 0)
    );
    assert_eq!(config.tagline_style, "accent");
}

#[test]
fn a_bad_table_falls_back_to_the_defaults_and_says_why() {
    for bad in [
        json!({ "typo_ms": 1 }),
        json!({ "type_ms": 0 }),
        json!({ "blink_ms": 1 }),
        json!({ "blink_ms": 166 }),
        json!({ "blink_ms": 60_000 }),
        json!({ "blinks": 99 }),
        json!({ "tagline_style": "#ff0000" }),
        json!({ "tagline": "yes" }),
        json!({ "animate": "no" }),
        json!({ "reduced_motion": "yes" }),
        json!({ "hint_style": "#ff0000" }),
        json!({ "hint_key_style": "loud" }),
        json!({ "hints": ["a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k"] }),
    ] {
        let (config, problem) = Config::from_value(&bad);
        assert_eq!(config, Config::default(), "{bad}");
        assert!(
            problem.is_some_and(|p| p.contains("plugin.ruvi-home.config")),
            "{bad}"
        );
    }
}

#[test]
fn blink_ms_below_floor_reports_the_minimum() {
    let (config, problem) = Config::from_value(&json!({ "blink_ms": 166 }));
    assert_eq!(config, Config::default());
    let problem = problem.expect("blink_ms < 167 must be rejected");
    assert!(problem.contains("blink_ms"), "{problem}");
    assert!(problem.contains("167"), "{problem}");
}

#[test]
fn default_timings_finish_within_five_seconds() {
    let frames = crate::timeline::frames(&Config::default(), true);
    let total_ms: u64 = frames.iter().filter_map(|f| f.ms).sum();
    assert!(
        total_ms <= 5_000,
        "default animation took {total_ms} ms, exceeding 5000 ms"
    );
}

#[test]
fn hints_can_be_turned_off_and_restyled() {
    let (config, problem) = Config::from_value(&json!({
        "hints": [], "hint_key_style": "accent", "hint_style": "normal"
    }));
    assert_eq!(problem, None);
    assert_eq!(config.hints, [] as [String; 0]);
    assert_eq!(
        (config.hint_key_style.as_str(), config.hint_style.as_str()),
        ("accent", "normal")
    );
}

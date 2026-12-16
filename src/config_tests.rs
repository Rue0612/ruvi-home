//! Reading `[plugin.ruvi-home.config]`.

use serde_json::json;

use super::*;

#[test]
fn an_empty_table_gives_the_brand_guide_timings() {
    let (config, problem) = Config::from_value(&json!({}));
    assert_eq!(problem, None);
    assert_eq!(config, Config::default());
    assert_eq!((config.type_ms, config.blink_ms), (140, 530));
    assert!(config.tagline);
}

#[test]
fn keys_override_the_defaults() {
    let (config, problem) = Config::from_value(&json!({
        "tagline": false, "type_ms": 80, "blinks": 0, "tagline_style": "accent"
    }));
    assert_eq!(problem, None);
    assert!(!config.tagline);
    assert_eq!((config.type_ms, config.blinks), (80, 0));
    assert_eq!(config.tagline_style, "accent");
}

#[test]
fn a_bad_table_falls_back_to_the_defaults_and_says_why() {
    for bad in [
        json!({ "typo_ms": 1 }),
        json!({ "type_ms": 0 }),
        json!({ "blink_ms": 60_000 }),
        json!({ "blinks": 99 }),
        json!({ "tagline_style": "#ff0000" }),
        json!({ "tagline": "yes" }),
    ] {
        let (config, problem) = Config::from_value(&bad);
        assert_eq!(config, Config::default(), "{bad}");
        assert!(
            problem.is_some_and(|p| p.contains("plugin.ruvi-home.config")),
            "{bad}"
        );
    }
}

//! The start screen's animation as a list of frames, worked out up front from
//! the config, so it can be tested without a clock.
//!
//! Two tracks run side by side. The name track follows the brand guide: the
//! cursor blinks on an empty line, `ruvi` is typed, and the cursor blinks a
//! few times (with the V from the second blink on) and then stays lit. The
//! tagline track starts once the name is typed: `made by rue`, erased back to
//! `made `, `with rust`, erased back to `made with `, then `love`, which
//! stays. The command hints show up when the cursor stops blinking.

use crate::art::{Cursor, NAME, Screen};
use crate::config::Config;

/// The tagline's phrases, in order: each one either extends the previous one
/// (typed) or is a start of it (erased back to it).
pub const TAGLINE: [&str; 5] = [
    "made by rue",
    "made ",
    "made with rust",
    "made with ",
    "made with love",
];

/// One frame: the screen and how long it stays, in milliseconds. The last
/// frame has `None`: it stays for good, so an idle Ruvi uses no CPU.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Frame {
    pub screen: Screen,
    pub ms: Option<u64>,
}

/// A track: states with how long each lasts; the last one lasts for good.
type Track<T> = Vec<(T, u64)>;

/// Maximum total duration of the start animation, in milliseconds.
const MAX_DURATION_MS: u64 = 5_000;

/// Every frame of the animation; `hints` says whether there are command
/// hints to show.
#[must_use]
pub fn frames(config: &Config, hints: bool) -> Vec<Frame> {
    if !config.animate || config.reduced_motion {
        return vec![Frame {
            screen: final_screen(config, hints),
            ms: None,
        }];
    }
    let name = name_track(config);
    let hints_track: Track<bool> = if hints {
        vec![(true, 0)]
    } else {
        vec![(false, 0)]
    };
    let typed_at = config.blink_ms * 2 + config.start_ms + config.type_ms * len_u64(NAME);
    let tagline = config.tagline.then(|| tagline_track(config, typed_at));
    let mut cuts: Vec<u64> = starts(&name);
    cuts.extend(starts(&hints_track));
    if let Some(track) = &tagline {
        cuts.extend(starts(track));
    }
    cuts.sort_unstable();
    cuts.dedup();
    let capped = cuts.last().copied().unwrap_or(0) > MAX_DURATION_MS;
    let mut frames: Vec<Frame> = Vec::new();
    for (index, &at) in cuts.iter().enumerate() {
        if capped && at >= MAX_DURATION_MS {
            break;
        }
        let &(typed, cursor) = state_at(&name, at);
        let screen = Screen {
            typed,
            cursor,
            tagline: tagline.as_ref().map(|t| state_at(t, at).clone()),
            hints: *state_at(&hints_track, at),
        };
        let ms = if capped {
            let next = cuts
                .get(index + 1)
                .copied()
                .unwrap_or(MAX_DURATION_MS)
                .min(MAX_DURATION_MS);
            Some(next - at)
        } else {
            cuts.get(index + 1).map(|next| next - at)
        };
        push_frame(&mut frames, screen, ms);
    }
    if capped {
        push_frame(&mut frames, final_screen(config, hints), None);
    }
    frames
}

fn final_screen(config: &Config, hints: bool) -> Screen {
    Screen {
        typed: NAME.len(),
        cursor: Cursor::Faceted,
        tagline: config
            .tagline
            .then(|| TAGLINE[TAGLINE.len() - 1].to_owned()),
        hints,
    }
}

fn push_frame(frames: &mut Vec<Frame>, screen: Screen, ms: Option<u64>) {
    match frames.last_mut() {
        Some(last) if last.screen == screen => {
            last.ms = last.ms.zip(ms).map(|(a, b)| a + b);
        }
        _ => frames.push(Frame { screen, ms }),
    }
}

fn name_track(config: &Config) -> Track<(usize, Cursor)> {
    let (blink, at_end) = (config.blink_ms, NAME.len());
    let mut track = vec![
        ((0, Cursor::Plain), blink),
        ((0, Cursor::Hidden), blink),
        ((0, Cursor::Plain), config.start_ms),
    ];
    track.extend((1..=at_end).map(|typed| ((typed, Cursor::Plain), config.type_ms)));
    track.push(((at_end, Cursor::Plain), blink));
    track.push(((at_end, Cursor::Hidden), blink));
    for _ in 0..config.blinks {
        track.push(((at_end, Cursor::Faceted), blink));
        track.push(((at_end, Cursor::Hidden), blink));
    }
    track.push(((at_end, Cursor::Faceted), 0));
    track
}

/// The tagline, empty until `start` milliseconds in.
fn tagline_track(config: &Config, start: u64) -> Track<String> {
    let mut track: Track<String> = vec![(String::new(), start)];
    let mut now = String::new();
    for (index, phrase) in TAGLINE.iter().enumerate() {
        if phrase.starts_with(now.as_str()) {
            for letter in phrase[now.len()..].chars() {
                now.push(letter);
                track.push((now.clone(), config.tagline_type_ms));
            }
            if index + 1 < TAGLINE.len() {
                track.push((now.clone(), config.tagline_hold_ms));
            }
        } else {
            while now.as_str() != *phrase && now.pop().is_some() {
                track.push((now.clone(), config.tagline_erase_ms));
            }
        }
    }
    track
}

/// When each state of `track` starts.
fn starts<T>(track: &Track<T>) -> Vec<u64> {
    track
        .iter()
        .scan(0, |at, (_, ms)| {
            let start = *at;
            *at += ms;
            Some(start)
        })
        .collect()
}

/// The state of `track` at `at` milliseconds.
fn state_at<T>(track: &Track<T>, at: u64) -> &T {
    let index = starts(track)
        .iter()
        .rposition(|&start| start <= at)
        .unwrap_or(0);
    &track[index].0
}

fn len_u64(text: &str) -> u64 {
    u64::try_from(text.len()).unwrap_or(u64::MAX)
}

#[cfg(test)]
#[path = "timeline_tests.rs"]
mod tests;

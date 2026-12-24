use crate::state::soundpack::KeyDefinition;
use std::collections::HashSet;

type Segment = [f32; 2];

/// Match playback's frame rounding and clip to the decoded buffer's EOF.
/// Clamp before multiplying by channel count, and reject empty slices.
pub(super) fn clipped_frames(
    [start, end]: Segment,
    sample_rate: u32,
    frame_count: usize,
) -> Option<[usize; 2]> {
    if !start.is_finite() || !end.is_finite() || start < 0.0 || start >= end {
        return None;
    }
    let frame_at = |ms: f32| (((ms as f64) / 1000.0) * (sample_rate as f64)) as usize;
    let start = frame_at(start).min(frame_count);
    let end = frame_at(end).min(frame_count);
    (start < end).then_some([start, end])
}

#[derive(Clone, Copy)]
struct Take {
    press: Segment,
    release: Option<Segment>,
}

impl Take {
    fn parse(timing: &[Segment]) -> Option<Self> {
        match timing {
            [press] => Some(Self {
                press: *press,
                release: None,
            }),
            [press, release] => Some(Self {
                press: *press,
                release: Some(*release),
            }),
            _ => None,
        }
    }
}

/// One key in the active keyboard pack. Only timings are stored here.
/// All takes reference the same decoded buffer.
pub(super) struct KeyPlayback {
    takes: Vec<Take>,
    last: Option<usize>,
    previous: Option<usize>,
    pending_release: Option<Segment>,
}

impl KeyPlayback {
    pub(super) fn new(
        def: &KeyDefinition,
        single: bool,
        frame_count: usize,
        sample_rate: u32,
    ) -> Option<Self> {
        let base = Take::parse(&def.timing)?;
        let mut takes = vec![base];
        if single && !def.variants.is_empty() {
            // Compare effective source-frame ranges: two takes that become the
            // same slice after rounding/clipping would defeat the no-repeat rule.
            let frames = |segment| clipped_frames(segment, sample_rate, frame_count);
            let mut seen = HashSet::new();
            if let Some(press) = frames(base.press) {
                seen.insert(press);
            }
            for variant in &def.variants {
                let Some(take) = Take::parse(&variant.timing) else {
                    continue;
                };
                let Some(press) = frames(take.press) else {
                    continue;
                };
                // A malformed release invalidates the whole take, not just its release.
                if take.release.is_some_and(|release| frames(release).is_none()) {
                    continue;
                }
                if seen.insert(press) {
                    // Keep the original milliseconds. The player clips to the actual
                    // buffer at playback, including after a device-rate change.
                    takes.push(take);
                }
            }
        }
        Some(Self {
            takes,
            last: None,
            previous: None,
            pending_release: None,
        })
    }

    /// Called only for debounced transitions. A release consumes the exact
    /// selection made on press, even when another key was played in between.
    pub(super) fn event(&mut self, down: bool, enabled: bool, variants: bool) -> Option<Segment> {
        if !down {
            return self.pending_release.take().filter(|_| enabled);
        }
        if !enabled {
            self.pending_release = None;
            return None;
        }
        let n = self.takes.len();
        // With three takes, excluding two would force a repeating ABC loop.
        // For larger pools skip both recent indices without retrying a draw.
        let index = match (variants, n, self.last, self.previous) {
            (false, _, _, _) | (_, 1, _, _) => 0,
            (_, _, None, _) => rand::random_range(0..n),
            (_, 4.., Some(a), Some(b)) if a != b => {
                let draw = rand::random_range(0..n - 2);
                let draw = draw + usize::from(draw >= a.min(b));
                draw + usize::from(draw >= a.max(b))
            }
            (_, _, Some(last), _) => {
                let draw = rand::random_range(0..n - 1);
                draw + usize::from(draw >= last)
            }
        };
        if self.last != Some(index) {
            self.previous = self.last;
        }
        self.last = Some(index);
        let take = self.takes[index];
        self.pending_release = take.release;
        Some(take.press)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(json: &str, single: bool) -> KeyPlayback {
        let def = serde_json::from_str(json).unwrap();
        KeyPlayback::new(&def, single, 100, 1000).unwrap()
    }

    #[test]
    fn legacy_keys_keep_their_timing() {
        let mut press = key(r#"{"timing":[[0,20]]}"#, true);
        let mut both = key(r#"{"timing":[[0,20],[20,40]]}"#, true);
        for _ in 0..3 {
            assert_eq!(press.event(true, true, true), Some([0., 20.]));
            assert_eq!(press.event(false, true, true), None);
            assert_eq!(both.event(true, true, true), Some([0., 20.]));
            assert_eq!(both.event(false, true, true), Some([20., 40.]));
        }
    }

    #[test]
    fn interleaved_keys_never_repeat_or_cross_releases() {
        let json = r#"{"timing":[[0,10],[10,20]], "variants":[
            {"timing":[[20,30],[30,40]]}, {"timing":[[40,50]]}
        ]}"#;
        let mut a = key(json, true);
        let mut b = key(
            r#"{"timing":[[60,70],[70,80]],"variants":[{"timing":[[80,90],[90,100]]}]}"#,
            true,
        );
        assert_eq!(a.takes.len(), 3);
        let (mut last_a, mut last_b) = (None, None);
        for _ in 0..1000 {
            let pa = a.event(true, true, true).unwrap();
            let pb = b.event(true, true, true).unwrap();
            assert_ne!(Some(pa), last_a);
            assert_ne!(Some(pb), last_b);
            last_a = Some(pa);
            last_b = Some(pb);
            let expected = match pa[0] as u32 {
                0 => Some([10., 20.]),
                20 => Some([30., 40.]),
                40 => None,
                _ => panic!("wrong key"),
            };
            assert_eq!(a.event(false, true, true), expected);
            assert_eq!(b.event(false, true, true), Some([pb[1], pb[1] + 10.]));
            assert_eq!(b.event(false, true, true), None);
        }
    }

    #[test]
    fn bad_variants_and_duplicate_presses_do_not_displace_the_base() {
        let json = r#"{"timing":[[0,10]],"variants":[
            null, {}, {"timing":[["no",10]]}, {"timing":[[0,10],[20,30]]},
            {"timing":[[5,4]]}, {"timing":[[-1,4]]}, {"timing":[[4,4]]},
            {"timing":[[10,20],[100,101]]}, {"timing":[[100,110]]},
            {"timing":[[1,3],[3,4],[5,6]]},
            {"timing":[[40,50]]}
        ]}"#;
        assert_eq!(key(json, true).takes.len(), 2);
        assert_eq!(key(json, false).takes.len(), 1);
        assert_eq!(
            key(r#"{"timing":[[0,10]],"variants":false}"#, true)
                .takes
                .len(),
            1
        );
    }

    #[test]
    fn overlong_variant_press_and_release_are_clipped_at_eof() {
        let mut k = key(
            r#"{"timing":[[0,10]],"variants":[{"timing":[[10,101],[88,101]]}]}"#,
            true,
        );
        assert_eq!(k.takes.len(), 2);
        // Force base first, then the only other take.
        assert_eq!(k.event(true, true, false), Some([0., 10.]));
        assert_eq!(k.event(false, true, true), None);
        let press = k.event(true, true, true).unwrap();
        let release = k.event(false, true, true).unwrap();
        assert_eq!(clipped_frames(press, 1000, 100), Some([10, 100]));
        assert_eq!(clipped_frames(release, 1000, 100), Some([88, 100]));
    }

    #[test]
    fn duplicate_presses_after_eof_clipping_are_skipped() {
        let k = key(
            r#"{"timing":[[90,101]],"variants":[
                {"timing":[[90,102]]},{"timing":[[80,103]]},
                {"timing":[[80,104]]},{"timing":[[75,75.5]]}
            ]}"#,
            true,
        );
        assert_eq!(k.takes.len(), 2);
        assert_eq!(k.takes[1].press, [80., 103.]);
    }

    #[test]
    fn fractional_eof_clamps_to_the_last_complete_stereo_frame() {
        // 4409 frames at 44.1 kHz ends just before 100 ms.
        let frame_count = 4409;
        let frames = clipped_frames([99., 100.], 44100, frame_count).unwrap();
        assert_eq!(frames, [4365, 4409]);
        let [start, end] = frames.map(|frame| frame * 2);
        assert_eq!((start, end), (8730, 8818));
        assert_eq!(clipped_frames([100., 101.], 44100, frame_count), None);
        assert_eq!(clipped_frames([-1., 100.], 44100, frame_count), None);
        assert_eq!(clipped_frames([99., f32::MAX], 44100, frame_count), Some(frames));
    }

    #[test]
    fn larger_pools_skip_both_recent_presses() {
        let mut k = key(
            r#"{"timing":[[0,10]],"variants":[
            {"timing":[[10,20]]},{"timing":[[20,30]]},{"timing":[[30,40]]}
        ]}"#,
            true,
        );
        let mut recent = [None, None];
        for _ in 0..1000 {
            let press = k.event(true, true, true);
            assert!(!recent.contains(&press));
            recent = [recent[1], press];
            assert_eq!(k.event(false, true, true), None);
        }
    }

    #[test]
    fn changing_mode_while_held_keeps_the_matching_release() {
        let mut k = key(
            r#"{"timing":[[0,10],[10,20]],"variants":[{"timing":[[20,30],[30,40]]}]}"#,
            true,
        );
        assert_eq!(k.event(true, true, false), Some([0., 10.]));
        assert_eq!(k.event(false, true, true), Some([10., 20.]));
        assert_eq!(k.event(true, true, true), Some([20., 30.]));
        assert_eq!(k.event(false, true, false), Some([30., 40.]));
        for _ in 0..3 {
            assert_eq!(k.event(true, true, false), Some([0., 10.]));
            assert_eq!(k.event(false, true, false), Some([10., 20.]));
        }
    }

    #[test]
    fn no_orphan_release_after_mute_or_pack_switch() {
        let json = r#"{"timing":[[0,10],[10,20]]}"#;
        let mut k = key(json, true);
        assert_eq!(k.event(true, false, true), None);
        assert_eq!(k.event(false, true, true), None);
        assert!(k.event(true, true, true).is_some());
        assert_eq!(k.event(false, false, true), None);
        assert!(k.event(true, true, true).is_some());
        k = key(json, true);
        assert_eq!(k.event(false, true, true), None);
    }
}

use crate::state::soundpack::KeyDefinition;
use std::collections::HashSet;

type Segment = [f32; 2];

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
    pub(super) fn new(def: &KeyDefinition, single: bool, duration_ms: f64) -> Option<Self> {
        let base = Take::parse(&def.timing)?;
        let mut takes = vec![base];
        if single && !def.variants.is_empty() {
            // Two choices sharing a press would defeat the no-repeat rule.
            let identity = |press: Segment| press.map(|ms| (ms + 0.0).to_bits());
            let mut seen = HashSet::from([identity(base.press)]);
            for variant in &def.variants {
                let Some(take) = Take::parse(&variant.timing) else {
                    continue;
                };
                if variant
                    .timing
                    .iter()
                    .all(|&[start, end]| start >= 0.0 && start < end && end <= duration_ms as f32)
                    && seen.insert(identity(take.press))
                {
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
        KeyPlayback::new(&def, single, 100.0).unwrap()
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
            {"timing":[[10,20],[88,101]]}, {"timing":[[1,3],[3,4],[5,6]]},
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

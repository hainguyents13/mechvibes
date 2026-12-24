//! Tells a modifier press from a release on macOS.
//!
//! macOS reports every modifier with the same event type, `FlagsChanged`: a key
//! code plus the state of all modifiers after the change. The direction has to
//! be read from the bits that belong to that key. Comparing the whole flag set
//! with the previous one is not enough: a release posted by another app while
//! nothing is held leaves the flags as they were, and used to count as a press.
//!
//! This file only deals in plain numbers, so its tests need no keyboard.

/// First and last key code of the block macOS gives to modifiers.
const FIRST_CODE: u16 = 54;
const LAST_CODE: u16 = 63;

/// The flag bits that describe one modifier key.
struct ModifierBits {
    /// Set while the key, or its twin on the other side, is down
    /// (`kCGEventFlagMask*`).
    shared: u64,
    /// Set while this very key is down (`NX_DEVICE*KEYMASK` in IOLLEvent.h).
    /// Zero for keys that have no left and right version.
    own_side: u64,
    /// Same as `own_side`, for the twin key.
    other_side: u64,
    /// Key code of the twin, or the key's own code when it has none.
    twin: u16,
}

fn modifier_bits(code: u16) -> Option<ModifierBits> {
    const CAPS_LOCK: u64 = 1 << 16;
    const SHIFT: u64 = 1 << 17;
    const CONTROL: u64 = 1 << 18;
    const OPTION: u64 = 1 << 19;
    const COMMAND: u64 = 1 << 20;
    const FUNCTION: u64 = 1 << 23;

    const LEFT_CONTROL: u64 = 0x0001;
    const LEFT_SHIFT: u64 = 0x0002;
    const RIGHT_SHIFT: u64 = 0x0004;
    const LEFT_COMMAND: u64 = 0x0008;
    const RIGHT_COMMAND: u64 = 0x0010;
    const LEFT_OPTION: u64 = 0x0020;
    const RIGHT_OPTION: u64 = 0x0040;
    const RIGHT_CONTROL: u64 = 0x2000;

    let (shared, own_side, other_side, twin) = match code {
        54 => (COMMAND, RIGHT_COMMAND, LEFT_COMMAND, 55),
        55 => (COMMAND, LEFT_COMMAND, RIGHT_COMMAND, 54),
        56 => (SHIFT, LEFT_SHIFT, RIGHT_SHIFT, 60),
        57 => (CAPS_LOCK, 0, 0, 57),
        58 => (OPTION, LEFT_OPTION, RIGHT_OPTION, 61),
        59 => (CONTROL, LEFT_CONTROL, RIGHT_CONTROL, 62),
        60 => (SHIFT, RIGHT_SHIFT, LEFT_SHIFT, 56),
        61 => (OPTION, RIGHT_OPTION, LEFT_OPTION, 58),
        62 => (CONTROL, RIGHT_CONTROL, LEFT_CONTROL, 59),
        63 => (FUNCTION, 0, 0, 63),
        _ => return None,
    };
    Some(ModifierBits {
        shared,
        own_side,
        other_side,
        twin,
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModifierChange {
    Press,
    Release,
}

/// Remembers which modifiers were reported as pressed.
pub struct ModifierTracker {
    /// One bit per key code, counted from `FIRST_CODE`.
    held: u16,
}

impl ModifierTracker {
    pub const fn new() -> Self {
        ModifierTracker { held: 0 }
    }

    /// What a `FlagsChanged` event says about the key `code`.
    ///
    /// `None` when nothing was released: the key was not held to begin with, or
    /// `code` is not a modifier.
    ///
    /// For Caps Lock the flag is the lock, not the key, so turning it on is a
    /// press and turning it off is a release.
    pub fn update(&mut self, code: u16, flags: u64) -> Option<ModifierChange> {
        let bits = modifier_bits(code)?;
        let was_held = self.is_held(code);

        if self.is_down(code, &bits, flags) {
            // A press is reported even for a key already held. If its release
            // never reached us, that brings listeners back in step.
            self.held |= held_bit(code);
            Some(ModifierChange::Press)
        } else {
            self.held &= !held_bit(code);
            if was_held {
                Some(ModifierChange::Release)
            } else {
                None
            }
        }
    }

    fn is_down(&self, code: u16, bits: &ModifierBits, flags: u64) -> bool {
        if flags & bits.shared == 0 {
            return false;
        }
        if flags & (bits.own_side | bits.other_side) != 0 {
            return flags & bits.own_side != 0;
        }
        // Events made by software can leave out which side is down. If the twin
        // is held, the shared bit is on because of it, not because of this key.
        bits.twin == code || !self.is_held(bits.twin)
    }

    fn is_held(&self, code: u16) -> bool {
        self.held & held_bit(code) != 0
    }
}

fn held_bit(code: u16) -> u16 {
    debug_assert!((FIRST_CODE..=LAST_CODE).contains(&code));
    1 << (code - FIRST_CODE)
}

#[cfg(test)]
mod tests {
    use super::ModifierChange::{Press, Release};
    use super::*;

    const RIGHT_COMMAND: u16 = 54;
    const LEFT_COMMAND: u16 = 55;
    const LEFT_SHIFT: u16 = 56;
    const CAPS_LOCK: u16 = 57;
    const LEFT_OPTION: u16 = 58;
    const LEFT_CONTROL: u16 = 59;
    const RIGHT_SHIFT: u16 = 60;
    const RIGHT_OPTION: u16 = 61;
    const RIGHT_CONTROL: u16 = 62;
    const FUNCTION: u16 = 63;

    /// Set on nearly every real event; says nothing about modifiers.
    const NON_COALESCED: u64 = 0x100;

    /// (left, right, shared bit, left side bit, right side bit)
    const PAIRS: [(u16, u16, u64, u64, u64); 4] = [
        (LEFT_CONTROL, RIGHT_CONTROL, 0x4_0000, 0x1, 0x2000),
        (LEFT_SHIFT, RIGHT_SHIFT, 0x2_0000, 0x2, 0x4),
        (LEFT_COMMAND, RIGHT_COMMAND, 0x10_0000, 0x8, 0x10),
        (LEFT_OPTION, RIGHT_OPTION, 0x8_0000, 0x20, 0x40),
    ];
    const CAPS_LOCK_FLAG: u64 = 0x1_0000;
    const FUNCTION_FLAG: u64 = 0x80_0000;

    #[test]
    fn releases_posted_while_nothing_is_held_are_not_presses() {
        let mut tracker = ModifierTracker::new();
        for _ in 0..3 {
            for code in FIRST_CODE..=LAST_CODE {
                assert_eq!(tracker.update(code, 0), None, "key {}", code);
                assert_eq!(tracker.update(code, NON_COALESCED), None, "key {}", code);
            }
        }
        assert_eq!(tracker.held, 0);
    }

    /// The burst must not break the keys the hotkey depends on either.
    #[test]
    fn real_presses_still_count_after_a_burst_of_releases() {
        let mut tracker = ModifierTracker::new();
        for code in FIRST_CODE..=LAST_CODE {
            tracker.update(code, 0);
        }
        assert_eq!(tracker.update(LEFT_CONTROL, 0x4_0101), Some(Press));
        assert_eq!(tracker.update(LEFT_OPTION, 0xC_0121), Some(Press));
        assert_eq!(tracker.update(LEFT_CONTROL, 0x8_0120), Some(Release));
        assert_eq!(tracker.update(LEFT_OPTION, 0x100), Some(Release));
    }

    #[test]
    fn a_burst_releases_a_held_key_once() {
        let mut tracker = ModifierTracker::new();
        assert_eq!(tracker.update(LEFT_CONTROL, 0x4_0101), Some(Press));
        assert_eq!(tracker.update(LEFT_CONTROL, 0), Some(Release));
        assert_eq!(tracker.update(LEFT_CONTROL, 0), None);
        // The finger comes off the key after the burst.
        assert_eq!(tracker.update(LEFT_CONTROL, NON_COALESCED), None);
    }

    /// A release for a key that is up says so even while other keys are down.
    #[test]
    fn releases_of_keys_that_are_up_are_ignored_while_others_are_held() {
        let mut tracker = ModifierTracker::new();
        let flags = 0x2_0102;
        assert_eq!(tracker.update(LEFT_SHIFT, flags), Some(Press));
        for code in FIRST_CODE..=LAST_CODE {
            if code != LEFT_SHIFT {
                assert_eq!(tracker.update(code, flags), None, "key {}", code);
            }
        }
        assert_eq!(tracker.update(LEFT_SHIFT, NON_COALESCED), Some(Release));
    }

    #[test]
    fn each_side_is_released_on_its_own() {
        for &(left, right, shared, left_bit, right_bit) in PAIRS.iter() {
            for &(first, first_bit, second, second_bit) in [
                (left, left_bit, right, right_bit),
                (right, right_bit, left, left_bit),
            ]
            .iter()
            {
                let mut tracker = ModifierTracker::new();
                let both = shared | first_bit | second_bit;
                assert_eq!(tracker.update(first, shared | first_bit), Some(Press));
                assert_eq!(tracker.update(second, both), Some(Press));
                assert_eq!(tracker.update(first, shared | second_bit), Some(Release));
                assert_eq!(tracker.update(second, 0), Some(Release));
            }
        }
    }

    #[test]
    fn events_without_side_bits_are_understood() {
        for &(left, right, shared, _, _) in PAIRS.iter() {
            let mut tracker = ModifierTracker::new();
            assert_eq!(tracker.update(left, shared), Some(Press));
            assert_eq!(tracker.update(left, 0), Some(Release));
            assert_eq!(tracker.update(right, shared), Some(Press));
            assert_eq!(tracker.update(right, 0), Some(Release));
        }
    }

    /// Both sides are down and one goes up in an event that does not say which
    /// side is left: the shared bit is still on, for the key still held.
    #[test]
    fn one_side_goes_up_without_side_bits() {
        for &(left, right, shared, left_bit, right_bit) in PAIRS.iter() {
            let mut tracker = ModifierTracker::new();
            tracker.update(left, shared | left_bit);
            tracker.update(right, shared | left_bit | right_bit);
            assert_eq!(tracker.update(left, shared), Some(Release));
            assert_eq!(tracker.update(right, 0), Some(Release));
        }
    }

    #[test]
    fn a_missed_release_does_not_hide_the_next_press() {
        let mut tracker = ModifierTracker::new();
        assert_eq!(tracker.update(LEFT_OPTION, 0x8_0120), Some(Press));
        assert_eq!(tracker.update(LEFT_OPTION, 0x8_0120), Some(Press));
        assert_eq!(tracker.update(LEFT_OPTION, 0x100), Some(Release));
    }

    #[test]
    fn caps_lock_follows_the_lock() {
        let mut tracker = ModifierTracker::new();
        assert_eq!(tracker.update(CAPS_LOCK, CAPS_LOCK_FLAG), Some(Press));
        // The lock stays on while other modifiers come and go.
        assert_eq!(
            tracker.update(LEFT_SHIFT, CAPS_LOCK_FLAG | 0x2_0002),
            Some(Press)
        );
        assert_eq!(tracker.update(LEFT_SHIFT, CAPS_LOCK_FLAG), Some(Release));
        assert_eq!(tracker.update(CAPS_LOCK, 0), Some(Release));
        assert_eq!(tracker.update(CAPS_LOCK, CAPS_LOCK_FLAG), Some(Press));
    }

    #[test]
    fn fn_is_pressed_and_released() {
        let mut tracker = ModifierTracker::new();
        assert_eq!(tracker.update(FUNCTION, FUNCTION_FLAG), Some(Press));
        assert_eq!(tracker.update(FUNCTION, 0), Some(Release));
    }

    /// Key code 0 is the letter A, and is what a made-up event carries when its
    /// author set no key code.
    #[test]
    fn key_codes_that_are_not_modifiers_are_ignored() {
        let mut tracker = ModifierTracker::new();
        for &code in [0, 46, 53, 64, 179, u16::MAX].iter() {
            assert_eq!(tracker.update(code, 0), None);
            assert_eq!(tracker.update(code, 0x4_0101), None);
        }
    }
}

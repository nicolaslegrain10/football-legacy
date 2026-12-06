//! QTE cadence: how often the character gets a playable moment in a match.
//!
//! Target: `qte_per_90` QTEs (10 by default) for 90 minutes on the pitch,
//! i.e. roughly one every 9 minutes. The target is computed when the character
//! steps onto the pitch (kick-off or substitution) from the time left, then
//! split into equal windows. Each window has a deadline drawn from a dedicated
//! random stream, so matches without the character are not affected.
//!
//! - Natural triggers (attacks, pressing, defending, penalties) stay as they
//!   were, but only while the cumulative quota is open: no more QTEs than
//!   windows already opened.
//! - When a window's deadline passes without a QTE, the engine opens a
//!   coherent opportunity on the next possession (see `MatchSession`).
//! - Only choices that lead to a QTE count. After a choice without QTE the
//!   opportunity is rescheduled a few possessions later; in automatic mode
//!   the character then goes for an action with a QTE.
//! - A chain or a genuine shot for the character may use the next window in
//!   advance, never more than the target. Without credit, a teammate takes the
//!   shot, including on penalties. A planned situation can also be weighted
//!   by the score late in the match without creating another window.

use crate::rng::Rng;
use serde::{Deserialize, Serialize};

/// The first half of a window is reserved for an organic opportunity.
const DEADLINE_SPAN: (f32, f32) = (0.5, 0.75);
/// The final window starts prompting earlier so refusals still leave time
/// for another chance before the whistle.
const FINAL_DEADLINE_SPAN: (f32, f32) = (0.15, 0.5);

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct QtePlan {
    /// Phase at which the character stepped onto the pitch.
    pub start_phase: u32,
    /// Last phase of the match (exclusive).
    pub end_phase: u32,
    /// Number of QTEs planned for the time left.
    pub target: u8,
    /// Absolute phase of each window's deadline.
    pub deadlines: Vec<u32>,
    /// No planned opportunity before this phase (after a choice without QTE).
    pub retry_after: u32,
    /// Opportunities declined (choice without QTE) since the last QTE.
    #[serde(default)]
    pub declined: u8,
}

impl QtePlan {
    pub fn new(
        seed: u64,
        fixture: u64,
        start_phase: u32,
        end_phase: u32,
        phases_per_minute: f32,
        qte_per_90: f32,
    ) -> Self {
        let remaining = end_phase.saturating_sub(start_phase);
        let minutes = remaining as f32 / phases_per_minute.max(0.01);
        let target = (qte_per_90 * minutes / 90.0).round().clamp(0.0, 60.0) as u8;
        let mut rng = Rng::stream(seed, "qte-cadence", &[fixture, start_phase as u64]);
        let window = Self::window_len(remaining, target);
        let deadlines = (0..target)
            .map(|k| {
                let (early, late) = if k + 1 == target {
                    FINAL_DEADLINE_SPAN
                } else {
                    DEADLINE_SPAN
                };
                let at = window * (k as f32 + rng.range_f32(early, late));
                (start_phase + at.floor() as u32).min(end_phase.saturating_sub(1))
            })
            .collect();
        Self {
            start_phase,
            end_phase,
            target,
            deadlines,
            retry_after: start_phase,
            declined: 0,
        }
    }

    fn window_len(remaining: u32, target: u8) -> f32 {
        if target == 0 {
            0.0
        } else {
            remaining as f32 / target as f32
        }
    }

    /// Length of a window, in phases.
    pub fn window(&self) -> f32 {
        Self::window_len(self.end_phase.saturating_sub(self.start_phase), self.target)
    }

    /// Number of windows opened at `phase`: the cumulative QTE quota.
    pub fn opened(&self, phase: u32) -> u8 {
        if self.target == 0 || phase < self.start_phase {
            return 0;
        }
        let k = ((phase - self.start_phase) as f32 / self.window()).floor() as u32 + 1;
        k.min(self.target as u32) as u8
    }

    /// A natural trigger may open a QTE moment.
    pub fn allows(&self, phase: u32, played: u8) -> bool {
        played < self.opened(phase)
    }

    /// The next window's deadline has passed without a QTE: an opportunity
    /// must be created now.
    pub fn due(&self, phase: u32, played: u8) -> bool {
        (played as usize) < self.deadlines.len()
            && phase >= self.deadlines[played as usize]
            && phase >= self.retry_after
    }

    /// A chain (penalty won, box opened…) may still lead to a QTE: it may use
    /// the next window in advance, not more, so that the rest of the match
    /// is not left without any QTE.
    pub fn has_credit(&self, phase: u32, played: u8) -> bool {
        played < self.target && played <= self.opened(phase)
    }

    /// A choice without QTE was made at `phase`: reschedule shortly after,
    /// sooner when the match is about to end.
    pub fn reschedule(&mut self, phase: u32) {
        let gap = if self.end_phase.saturating_sub(phase) <= 12 {
            1
        } else {
            3
        };
        self.retry_after = phase + gap;
        self.declined = self.declined.saturating_add(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_match_targets_ten_evenly_spread() {
        for seed in 0..50 {
            let p = QtePlan::new(seed, 7, 0, 180, 2.0, 10.0);
            assert_eq!(p.target, 10);
            for (k, d) in p.deadlines.iter().enumerate() {
                let lo = 18 * k as u32;
                assert!(*d >= lo && *d < lo + 18, "deadline {d} outside window {k}");
                if k < 9 {
                    assert!(*d >= lo + 9, "organic opportunities need half a window");
                }
            }
            assert!(*p.deadlines.last().unwrap() <= 171);
        }
    }

    #[test]
    fn target_follows_time_on_the_pitch() {
        // Youth match, 2 x 35 min.
        assert_eq!(QtePlan::new(1, 1, 0, 140, 2.0, 10.0).target, 8);
        // 2 x 40 min.
        assert_eq!(QtePlan::new(1, 1, 0, 160, 2.0, 10.0).target, 9);
        // Substitute coming on at the 60th minute of 90.
        assert_eq!(QtePlan::new(1, 1, 120, 180, 2.0, 10.0).target, 3);
        // Cameo of two minutes: no QTE planned.
        assert_eq!(QtePlan::new(1, 1, 176, 180, 2.0, 10.0).target, 0);
        // Extra time (120 min) would get 13.
        assert_eq!(QtePlan::new(1, 1, 0, 240, 2.0, 10.0).target, 13);
    }

    #[test]
    fn quota_opens_one_window_at_a_time() {
        let p = QtePlan::new(3, 1, 0, 180, 2.0, 10.0);
        assert_eq!(p.opened(0), 1);
        assert_eq!(p.opened(17), 1);
        assert_eq!(p.opened(18), 2);
        assert_eq!(p.opened(179), 10);
        assert!(p.allows(5, 0));
        assert!(!p.allows(5, 1));
        // One window ahead at most.
        assert!(p.has_credit(5, 1));
        assert!(!p.has_credit(5, 2));
        assert!(p.has_credit(179, 9));
        assert!(!p.has_credit(179, 10));
    }

    #[test]
    fn reschedule_delays_the_next_opportunity() {
        let mut p = QtePlan::new(3, 1, 0, 180, 2.0, 10.0);
        let d = p.deadlines[0];
        assert!(p.due(d, 0));
        p.reschedule(d);
        assert!(!p.due(d + 1, 0));
        assert!(p.due(d + 3, 0));
        // Close to full time, retry on the very next possession.
        p.reschedule(175);
        assert_eq!(p.retry_after, 176);
    }

    #[test]
    fn plan_is_deterministic() {
        assert_eq!(
            QtePlan::new(9, 4, 20, 180, 2.0, 10.0),
            QtePlan::new(9, 4, 20, 180, 2.0, 10.0)
        );
    }
}

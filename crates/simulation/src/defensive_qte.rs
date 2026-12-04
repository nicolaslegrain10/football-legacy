//! Defensive and goalkeeper gesture QTEs (FOO-8).
//!
//! The engine draws what the player must read (`DefenceCue`, from the match
//! RNG, so it is deterministic) and turns the raw measurements sent by the UI
//! into an execution quality and a verdict. A verdict only ever *imposes* a
//! foul or a failure that the gesture made unavoidable (tackling through the
//! man, diving after the ball is in, playing to a marked teammate…). A good
//! gesture is never a guaranteed success: `crate::defending` still rolls the
//! dice with the quality, the character's skills and the opposition.
//!
//! Automatic modes (`auto_resolve`, "let my player execute") never go
//! through this module: the simulation used by `balance-report` is unchanged.

use crate::match_engine::MatchSession;
use fl_domain::matchday::*;
use serde::{Deserialize, Serialize};

/// What the gesture imposes on the resolution.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Verdict {
    /// Nothing imposed: the dice decide, weighted by the quality.
    Play,
    /// The gesture is a foul (tackle through the man, late lunge, keeper
    /// taking the attacker, jumping into the attacker's back).
    Foul,
    /// The gesture cannot win the ball (wrong side, too late, out of reach,
    /// marked or under-hit target).
    Beaten,
}

/// Engine reading of a defensive measurement.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct DefenceReading {
    /// Execution quality 0..1.
    pub quality: f32,
    pub verdict: Verdict,
}

/// Goal size in metres, to measure dives in real distances.
const GOAL_W: f32 = 7.32;
const GOAL_H: f32 = 2.44;
/// Defender starting position along the box in an aerial duel.
pub const AERIAL_START: f32 = 0.5;
/// Time (ms) a keeper needs to cover the ground once he has left: a dive
/// started later than `flight_ms - SAVE_MIN_DIVE_MS` arrives after the ball.
pub const SAVE_MIN_DIVE_MS: i32 = 120;
/// Grace (ms) before the pass during which an interceptor may already move.
pub const INTERCEPT_GRACE_MS: u32 = 150;
/// A gesture this late (ms) is no commitment at all: the defender or the
/// keeper never went, so the attacker simply carries on (beaten, no foul).
pub const NO_COMMIT_MS: i32 = 900;
/// Slack (track fraction) accepted when checking a reported position.
const POSITION_SLACK: f32 = 0.05;

pub fn is_defence_kind(kind: QteKind) -> bool {
    matches!(
        kind,
        QteKind::Tackle
            | QteKind::Intercept
            | QteKind::Aerial
            | QteKind::Save
            | QteKind::RushOut
            | QteKind::Distribution
    )
}

fn rand_side(s: &mut MatchSession) -> i8 {
    if s.rng.chance(0.5) {
        -1
    } else {
        1
    }
}

/// Offset of `mag` (drawn in `lo..hi`) on a random side of `from`, kept in `0.05..0.95`.
fn offset(s: &mut MatchSession, from: f32, lo: f32, hi: f32) -> f32 {
    let side = rand_side(s) as f32;
    let mag = s.rng.range_f32(lo, hi);
    let to = from + side * mag;
    if (0.05..=0.95).contains(&to) {
        to
    } else {
        (from - side * mag).clamp(0.05, 0.95)
    }
}

/// Draws the cue of a defensive gesture QTE and sets its time limit.
/// Does nothing for other QTE kinds.
pub fn stage(
    s: &mut MatchSession,
    spec: &mut QteSpec,
    action: ActionKind,
    situation: SituationKind,
    tags: &[ContextTag],
) {
    let has = |t: ContextTag| tags.contains(&t);
    let tol = spec.window_ms as f32 / 1000.0;
    let cue = match spec.kind {
        QteKind::Tackle => {
            let mut exposed = s.rng.range_f32(700.0, 1300.0);
            if has(ContextTag::AttackerFast) {
                exposed -= 150.0;
            }
            let exposed_ms = exposed as u32;
            spec.duration_ms = exposed_ms + 1200;
            DefenceCue::Tackle {
                exposed_ms,
                attacker_side: rand_side(s),
                sliding: action == ActionKind::SlidingTackle,
            }
        }
        QteKind::Intercept => {
            let pass_ms = s.rng.range_f32(500.0, 900.0) as u32;
            let mut flight = s.rng.range_f32(450.0, 750.0);
            if has(ContextTag::AttackerFast) {
                // A fast runner is found with a quicker ball.
                flight -= 80.0;
            }
            let cross_ms = pass_ms + flight as u32;
            let start = 0.5;
            let lane = offset(s, start, 0.1, 0.3);
            let mut reach = 0.05 + tol * 0.4;
            if has(ContextTag::CoverBehind) {
                reach += 0.015;
            }
            // Reachable once the pass is played, with a margin to read it.
            let speed = ((lane - start).abs() / (flight / 1000.0) * 1.3).max(0.5);
            spec.duration_ms = cross_ms + 600;
            DefenceCue::Intercept {
                pass_ms,
                cross_ms,
                lane,
                start,
                speed,
                reach,
            }
        }
        QteKind::Aerial => {
            let landing = offset(s, AERIAL_START, 0.1, 0.3);
            let peak_ms = s.rng.range_f32(900.0, 1400.0) as u32;
            // In a crowded box the attacker stands right next to the drop.
            let (lo, hi) = if has(ContextTag::CrowdedBox) {
                (0.03, 0.08)
            } else {
                (0.06, 0.16)
            };
            let attacker_at = offset(s, landing, lo, hi);
            // Fast enough to reach the drop and the attacker well before the peak.
            let far = (landing - AERIAL_START)
                .abs()
                .max((attacker_at - AERIAL_START).abs());
            let speed = ((far + 0.05) / (peak_ms as f32 / 1000.0 * 0.6)).max(0.5);
            spec.duration_ms = peak_ms + 1000;
            DefenceCue::Aerial {
                landing,
                peak_ms,
                attacker_at,
                speed,
            }
        }
        QteKind::Save => {
            // Same aim distribution as the hidden shot zone of `defending`.
            let zone = s
                .rng
                .weighted_index(&[0.12, 0.08, 0.12, 0.26, 0.16, 0.26])
                .unwrap_or(3) as u8;
            let (col, row) = ((zone % 3) as f32, (zone / 3) as f32);
            let aim_x = (col + s.rng.range_f32(0.15, 0.85)) / 3.0;
            let aim_y = (row + s.rng.range_f32(0.15, 0.85)) / 2.0;
            let penalty = situation == SituationKind::PenaltyAgainst;
            let release_ms = if penalty {
                s.rng.range_f32(1200.0, 1800.0)
            } else {
                s.rng.range_f32(600.0, 1000.0)
            } as u32;
            let flight_ms = if penalty {
                450
            } else if situation == SituationKind::KeeperOneOnOne
                || has(ContextTag::ShooterCloseRange)
            {
                550
            } else {
                850
            };
            spec.duration_ms = release_ms + flight_ms + 600;
            DefenceCue::Save {
                release_ms,
                flight_ms,
                aim_x,
                aim_y,
                penalty,
            }
        }
        QteKind::RushOut => {
            let attacker_x = s.rng.range_f32(-0.8, 0.8);
            let mut touch = s.rng.range_f32(800.0, 1500.0);
            if has(ContextTag::AttackerFast) {
                touch -= 200.0;
            }
            let touch_ms = touch as u32;
            spec.duration_ms = touch_ms + 1200;
            DefenceCue::RushOut {
                attacker_x,
                touch_ms,
            }
        }
        QteKind::Distribution => {
            let throw = action == ActionKind::QuickThrow;
            let (lo, hi) = if throw { (0.25, 0.6) } else { (0.5, 1.0) };
            let mut targets: Vec<DistributionTarget> = (0..3)
                .map(|i| DistributionTarget {
                    x: -0.75 + 0.75 * i as f32 + s.rng.range_f32(-0.15, 0.15),
                    distance: s.rng.range_f32(lo, hi),
                    marked: s.rng.chance(0.35),
                })
                .collect();
            if targets.iter().all(|t| t.marked) {
                let free = s.rng.range_u32(0, 2) as usize;
                targets[free].marked = false;
            }
            spec.duration_ms = 4000;
            DefenceCue::Distribution { targets, throw }
        }
        _ => return,
    };
    spec.defence = Some(cue);
}

/// Shared timing curve: 1 at the perfect instant, 0.85 at the edge of the
/// window, then down to 0.
fn timing(err_ms: f32, w: f32) -> f32 {
    let e = err_ms.abs();
    if e <= w {
        1.0 - 0.15 * e / w
    } else {
        (0.85 - (e - w) / (2.5 * w)).max(0.0)
    }
}

/// Shared distance curve: 1 on target, 0.85 at `tol`, then down with `slope`.
fn distance(err: f32, tol: f32, slope: f32) -> f32 {
    let tol = tol.max(1e-3);
    let err = err.abs();
    if err <= tol {
        1.0 - 0.15 * err / tol
    } else {
        (0.85 - (err - tol) * slope).max(0.0)
    }
}

fn finite(v: &[f32]) -> Result<(), String> {
    if v.iter().all(|x| x.is_finite()) {
        Ok(())
    } else {
        Err("non-finite QTE measurement".into())
    }
}

fn side_ok(side: i8) -> Result<(), String> {
    if (-1..=1).contains(&side) {
        Ok(())
    } else {
        Err("invalid side".into())
    }
}

/// Reads a raw defensive measurement. `Ok(None)` for QTE kinds that are not
/// defensive gestures and for `Auto` (the engine decides).
pub fn reading(spec: &QteSpec, input: &QteInput) -> Result<Option<DefenceReading>, String> {
    if !is_defence_kind(spec.kind) || matches!(input, QteInput::Auto) {
        return Ok(None);
    }
    let cue = spec.defence.as_ref().ok_or("QTE cue missing")?;
    let w = spec.window_ms.max(1) as f32;
    let tol = w / 1000.0;
    use Verdict::*;
    let (q, verdict) = match (cue, input) {
        (
            DefenceCue::Tackle {
                attacker_side,
                sliding,
                ..
            },
            QteInput::Tackle { error_ms, side },
        ) => {
            side_ok(*side)?;
            let e = *error_ms as f32;
            let late_limit = if *sliding { 2.0 * w } else { 3.0 * w };
            if e < -2.0 * w {
                // The ball is still on his foot: the tackle goes through the man.
                (0.1, Foul)
            } else if e > late_limit {
                // He is gone: a sliding tackle catches him from behind.
                let from_behind = *sliding && *error_ms < NO_COMMIT_MS;
                (0.1, if from_behind { Foul } else { Beaten })
            } else if *side == -*attacker_side {
                // Committed to the wrong side: he pushes the ball past.
                (0.15, Beaten)
            } else {
                let square = if *side == 0 { 0.85 } else { 1.0 };
                (timing(e, w) * square, Play)
            }
        }
        (
            DefenceCue::Intercept {
                pass_ms,
                cross_ms,
                lane,
                start,
                speed,
                reach,
            },
            QteInput::Intercept { position, moved_ms },
        ) => {
            finite(&[*position])?;
            let position = position.clamp(0.0, 1.0);
            let moved = (position - start).abs();
            let time = cross_ms.saturating_sub(*moved_ms) as f32 / 1000.0;
            if moved > speed * time + POSITION_SLACK {
                return Err("unreachable interception position".into());
            }
            let d = (position - lane).abs();
            let q = distance(d, reach * 0.5, 1.0 / (reach * 1.2));
            if moved > 0.02 && moved_ms + INTERCEPT_GRACE_MS < *pass_ms {
                // Moved before the pass: the passer sees it and plays the other lane.
                (q.min(0.15), Beaten)
            } else if d > 2.0 * reach {
                (q, Beaten)
            } else {
                (q, Play)
            }
        }
        (
            DefenceCue::Aerial {
                landing,
                peak_ms,
                attacker_at,
                speed,
            },
            QteInput::Aerial { position, error_ms },
        ) => {
            finite(&[*position])?;
            let position = position.clamp(0.0, 1.0);
            let time = (*peak_ms as i64 + *error_ms as i64).max(0) as f32 / 1000.0;
            if (position - AERIAL_START).abs() > speed * time + POSITION_SLACK {
                return Err("unreachable aerial position".into());
            }
            let ptol = tol + 0.04;
            let d = (position - landing).abs();
            let e = *error_ms as f32;
            let q = 0.5 * distance(d, ptol, 2.5) + 0.5 * timing(e, 1.5 * w);
            if e < -w && (position - attacker_at).abs() < 0.08 {
                // Jumped early into the attacker's back.
                (q.min(0.2), Foul)
            } else if e > 3.0 * w || d > 3.0 * ptol {
                // The attacker gets there first.
                (q.min(0.3), Beaten)
            } else {
                (q, Play)
            }
        }
        (
            DefenceCue::Save {
                flight_ms,
                aim_x,
                aim_y,
                penalty,
                ..
            },
            QteInput::Save {
                dive_x,
                dive_y,
                dive_ms,
            },
        ) => {
            finite(&[*dive_x, *dive_y])?;
            let dx = (dive_x.clamp(-0.5, 1.5) - aim_x) * GOAL_W;
            let dy = (dive_y.clamp(-0.5, 1.5) - aim_y) * GOAL_H;
            let d = dx.hypot(dy);
            // Reach in metres, shrinking when the dive starts late.
            let frac = (*dive_ms).max(0) as f32 / *flight_ms as f32;
            let reach = (1.0 + tol * 8.0) * (1.0 - 0.6 * frac).max(0.3);
            let q = distance(d, reach * 0.5, 0.85 / (reach * 1.5));
            if *dive_ms > *flight_ms as i32 - SAVE_MIN_DIVE_MS {
                // The ball is in before the keeper gets there.
                (q.min(0.1), Beaten)
            } else if !*penalty && *dive_ms < -(w as i32) {
                // Went before the strike: the shooter places it the other way.
                (q.min(0.15), Beaten)
            } else if d > 2.0 * reach {
                (q, Beaten)
            } else {
                (q, Play)
            }
        }
        (DefenceCue::RushOut { .. }, QteInput::RushOut { offset, error_ms }) => {
            finite(&[*offset])?;
            let atol = 0.15 + tol;
            let e = *error_ms as f32;
            let q = 0.5 * distance(*offset, atol, 2.0) + 0.5 * timing(e, 1.5 * w);
            if e > 3.0 * w && *error_ms < NO_COMMIT_MS {
                // Arrives after the attacker has the ball back: takes the man.
                (q.min(0.2), Foul)
            } else if e > 3.0 * w {
                // Never came out: the attacker finishes.
                (q.min(0.2), Beaten)
            } else if e < -2.5 * w || offset.abs() > 3.0 * atol {
                // Left too early (chipped / rounded) or near post left open.
                (q.min(0.2), Beaten)
            } else {
                (q, Play)
            }
        }
        (DefenceCue::Distribution { targets, throw }, QteInput::Distribution { target, power }) => {
            finite(&[*power])?;
            let t = targets
                .get(*target as usize)
                .ok_or("invalid distribution target")?;
            let ptol = if *throw { tol * 1.3 } else { tol };
            let power = power.clamp(0.0, 1.0);
            let err = power - t.distance;
            let mut q = distance(err, ptol, 3.0);
            if err > ptol {
                // Over-hit: the ball runs on past him.
                q *= 0.85;
            }
            if t.marked {
                (q.min(0.2), Beaten)
            } else if err < -2.0 * ptol {
                // Falls short: picked off on the way.
                (q.min(0.2), Beaten)
            } else {
                (q, Play)
            }
        }
        _ => return Err("QTE input does not match the QTE kind".into()),
    };
    Ok(Some(DefenceReading {
        quality: q.clamp(0.0, 1.0),
        verdict,
    }))
}

/// Goal zone 0..5 (top row L,C,R then bottom row L,C,R) of a point in goal units.
pub fn zone_of(x: f32, y: f32) -> u8 {
    let col = (x.clamp(0.0, 0.999) * 3.0) as u8;
    let row = (y.clamp(0.0, 0.999) * 2.0) as u8;
    row * 3 + col
}

/// The measurement of a perfect gesture for this cue (tests, documentation).
pub fn ideal_input(spec: &QteSpec) -> Option<QteInput> {
    Some(match spec.defence.as_ref()? {
        DefenceCue::Tackle { attacker_side, .. } => QteInput::Tackle {
            error_ms: 0,
            side: *attacker_side,
        },
        DefenceCue::Intercept { pass_ms, lane, .. } => QteInput::Intercept {
            position: *lane,
            moved_ms: *pass_ms,
        },
        DefenceCue::Aerial { landing, .. } => QteInput::Aerial {
            position: *landing,
            error_ms: 0,
        },
        DefenceCue::Save { aim_x, aim_y, .. } => QteInput::Save {
            dive_x: *aim_x,
            dive_y: *aim_y,
            dive_ms: 0,
        },
        DefenceCue::RushOut { .. } => QteInput::RushOut {
            offset: 0.0,
            error_ms: 0,
        },
        DefenceCue::Distribution { targets, .. } => {
            let (i, t) = targets.iter().enumerate().find(|(_, t)| !t.marked)?;
            QteInput::Distribution {
                target: i as u8,
                power: t.distance,
            }
        }
    })
}

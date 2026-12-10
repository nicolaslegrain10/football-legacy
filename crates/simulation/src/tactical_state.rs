//! Shared tactical state of a possession (FOO-9).
//!
//! One abstract snapshot of the move the character is about to take part in:
//! who has the ball, in which zone, how hard he is pressed, which teammates
//! call for it and how the opposition is set. No physics: positions are
//! zones and a few scalars. `build` derives the context tags, the QTE cues
//! (`gesture_cue`, `defensive_qte::stage`) and the chance quality used by
//! `resolve` from this single state, so what the player is shown is what the
//! engine resolves.
//!
//! Determinism: the state is drawn from its own stream
//! (`Rng::stream(cadence_seed, "tactical", [fixture, phase, intervention])`),
//! never from the match stream, and its inputs are the strengths of both
//! units, the score and the situation.

use crate::match_engine::{MatchSession, Players, Unit};
use crate::rng::Rng;
use fl_domain::matchday::{ContextTag, Side, SituationKind};
use serde::{Deserialize, Serialize};

/// Zone of the pitch the ball is in, from the point of view of the side
/// attacking.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum BallZone {
    OwnHalf,
    #[default]
    Midfield,
    FinalThird,
    Box,
}

/// Abstract snapshot of the possession around an intervention.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TacticalState {
    /// Side with the ball.
    pub attacking: Side,
    pub zone: BallZone,
    /// Pressure on the ball (0 free .. 1 smothered).
    pub pressure: f32,
    /// Side the nearest presser comes from (-1, 0 none, 1).
    pub pressure_side: i8,
    /// Teammates calling for the ball (0..3).
    pub mate_calls: u8,
    /// Height of the opposition defensive line (0 deep .. 1 high).
    pub line_height: f32,
    /// Defenders covering behind the first one (0..2).
    pub cover: u8,
    /// Players in the box (0..8).
    pub box_crowd: u8,
    /// Free space ahead of the ball carrier (0..1).
    pub space: f32,
    /// Shooting angle (0 byline .. 1 central).
    pub angle: f32,
    /// Pace of the runner against the character (0..1).
    pub runner_pace: f32,
    /// The opposition keeper is off his line.
    pub keeper_off_line: bool,
    /// The shot (or the shooter) is close to goal.
    pub close_range: bool,
    /// Roll deciding a weak-foot situation (kept in the state so it is drawn
    /// with the rest of the facts).
    pub weak_foot_roll: bool,
}

impl Default for TacticalState {
    fn default() -> Self {
        Self {
            attacking: Side::Home,
            zone: BallZone::Midfield,
            pressure: 0.4,
            pressure_side: 0,
            mate_calls: 0,
            line_height: 0.5,
            cover: 1,
            box_crowd: 4,
            space: 0.5,
            angle: 0.6,
            runner_pace: 0.5,
            keeper_off_line: false,
            close_range: false,
            weak_foot_roll: false,
        }
    }
}

const PRESSED: f32 = 0.55;
const FREE_SPACE: f32 = 0.62;
const TIGHT_ANGLE: f32 = 0.35;
const HIGH_LINE: f32 = 0.62;
const FAST_RUNNER: f32 = 0.65;

fn side_of(r: &mut Rng) -> i8 {
    if r.chance(0.5) {
        -1
    } else {
        1
    }
}

impl TacticalState {
    /// Builds the state of the move: which side attacks follows from the
    /// situation, the pressure from the strength of the defence against the
    /// passing of the attack, the rest from the situation and the stream.
    pub fn derive(
        s: &MatchSession,
        id: u32,
        situation: SituationKind,
        my_side: Side,
        players: &Players,
    ) -> Self {
        use SituationKind::*;
        let attacking = if situation.is_defensive() {
            my_side.other()
        } else {
            my_side
        };
        let defending = attacking.other();
        let mut r = Rng::stream(
            s.cadence_seed,
            "tactical",
            &[s.fixture.id as u64, s.phase as u64, id as u64],
        );
        let passing = s.unit(attacking, players, Unit::Passing);
        let defence = s.unit(defending, players, Unit::Defense);
        let attack = s.unit(attacking, players, Unit::Attack);
        // Strength gap, about -0.2..0.2 between two real teams.
        let edge = (attack - defence).clamp(-0.3, 0.3);
        let zone = match situation {
            InBoxChance | AerialDuel | KeeperCross | KeeperOneOnOne | Penalty | PenaltyAgainst
            | KeeperShot | CrossIncoming => BallZone::Box,
            EdgeOfBox | ShotToBlock | ThroughBallDefence | Counterattack => BallZone::FinalThird,
            AttackerDribbling => BallZone::Midfield,
            PressingTrigger | KeeperDistribution => BallZone::OwnHalf,
        };
        let pressure_base = match situation {
            Counterattack => 0.22,
            InBoxChance => 0.58,
            EdgeOfBox => 0.5,
            PressingTrigger => 0.45,
            _ => 0.42,
        };
        let pressure =
            (pressure_base + (defence - passing) * 0.8 + r.range_f32(-0.22, 0.22)).clamp(0.0, 1.0);
        let space = (1.0 - pressure
            + if situation == Counterattack {
                0.25
            } else {
                0.0
            }
            + r.range_f32(-0.2, 0.2))
        .clamp(0.0, 1.0);
        let mate_calls = {
            let base = match situation {
                Counterattack => 1.7,
                InBoxChance => 1.2,
                EdgeOfBox => 1.0,
                _ => 0.8,
            };
            // A pressed carrier finds fewer free teammates.
            (base - pressure * 0.8 + edge + r.range_f32(-0.8, 0.9))
                .round()
                .clamp(0.0, 3.0) as u8
        };
        let line_height = ((0.5 + edge * 0.6 - (defence - attack).max(0.0) * 0.2)
            + if situation == Counterattack {
                0.15
            } else {
                0.0
            }
            + r.range_f32(-0.3, 0.3))
        .clamp(0.0, 1.0);
        let cover = if r.chance(0.45 - edge * 0.5) {
            2
        } else if r.chance(0.5) {
            1
        } else {
            0
        };
        let box_crowd =
            (4.0 + if zone == BallZone::Box { 2.0 } else { 0.0 } + r.range_f32(-2.5, 2.5))
                .round()
                .clamp(0.0, 8.0) as u8;
        let angle = match situation {
            InBoxChance => r.range_f32(0.1, 1.0),
            _ => r.range_f32(0.4, 1.0),
        };
        let runner_pace =
            (0.35 + (attack - defence) * 0.5 + r.range_f32(-0.2, 0.45)).clamp(0.0, 1.0);
        let keeper_chance = match situation {
            Counterattack => 0.15,
            InBoxChance => 0.2,
            EdgeOfBox => 0.12,
            _ => 0.1,
        };
        let keeper_off_line = r.chance(keeper_chance);
        let close_range = match situation {
            KeeperOneOnOne => true,
            ShotToBlock | KeeperShot => r.chance(0.35),
            _ => zone == BallZone::Box,
        };
        let weak_foot_roll = r.chance(0.2);
        let pressure_side = if pressure > 0.3 { side_of(&mut r) } else { 0 };
        Self {
            attacking,
            zone,
            pressure,
            pressure_side,
            mate_calls,
            line_height,
            cover,
            box_crowd,
            space,
            angle,
            runner_pace,
            keeper_off_line,
            close_range,
            weak_foot_roll,
        }
    }

    /// Spatial and tactical context tags this state implies for `situation`.
    /// Only tags the situation makes use of are returned, as before.
    pub fn tags(&self, situation: SituationKind) -> Vec<ContextTag> {
        use ContextTag::*;
        use SituationKind::*;
        let mut t = Vec::new();
        let closing = self.pressure >= PRESSED;
        match situation {
            EdgeOfBox => {
                if closing {
                    t.push(DefenderClosing);
                }
                if self.mate_calls > 0 {
                    t.push(TeammateRunning);
                }
                if self.keeper_off_line {
                    t.push(KeeperOffLine);
                }
                if self.space >= FREE_SPACE {
                    t.push(OpenSpace);
                }
            }
            InBoxChance => {
                if closing {
                    t.push(DefenderClosing);
                }
                if self.mate_calls > 0 {
                    t.push(TeammateRunning);
                }
                if self.angle <= TIGHT_ANGLE {
                    t.push(TightAngle);
                }
                if self.keeper_off_line {
                    t.push(KeeperOffLine);
                }
            }
            Counterattack => {
                if self.space >= FREE_SPACE {
                    t.push(OpenSpace);
                }
                if self.mate_calls > 0 {
                    t.push(TeammateRunning);
                }
                if self.line_height >= HIGH_LINE {
                    t.push(HighDefensiveLine);
                }
                if self.keeper_off_line {
                    t.push(KeeperOffLine);
                }
            }
            CrossIncoming => {
                if closing {
                    t.push(DefenderClosing);
                }
            }
            AttackerDribbling | ThroughBallDefence => {
                if self.runner_pace >= FAST_RUNNER {
                    t.push(AttackerFast);
                }
                match self.cover {
                    2.. => t.push(CoverBehind),
                    0 => t.push(NoCover),
                    _ => {}
                }
            }
            AerialDuel | KeeperCross => {
                if self.box_crowd >= 6 {
                    t.push(CrowdedBox);
                }
            }
            ShotToBlock | KeeperShot => {
                if self.close_range {
                    t.push(ShooterCloseRange);
                }
            }
            KeeperOneOnOne => {
                t.push(ShooterCloseRange);
                if self.runner_pace >= FAST_RUNNER {
                    t.push(AttackerFast);
                }
            }
            Penalty | PressingTrigger | PenaltyAgainst | KeeperDistribution => {}
        }
        t
    }

    /// Every spatial tag the facts imply, whatever the situation: what the
    /// QTE staging reads (`tags` filters them to the ones a situation shows).
    pub fn tags_any(&self) -> Vec<ContextTag> {
        use ContextTag::*;
        let mut t = Vec::new();
        if self.pressure >= PRESSED {
            t.push(DefenderClosing);
        }
        if self.mate_calls > 0 {
            t.push(TeammateRunning);
        }
        if self.keeper_off_line {
            t.push(KeeperOffLine);
        }
        if self.angle <= TIGHT_ANGLE {
            t.push(TightAngle);
        }
        if self.space >= FREE_SPACE {
            t.push(OpenSpace);
        }
        if self.line_height >= HIGH_LINE {
            t.push(HighDefensiveLine);
        }
        if self.runner_pace >= FAST_RUNNER {
            t.push(AttackerFast);
        }
        match self.cover {
            2.. => t.push(CoverBehind),
            0 => t.push(NoCover),
            _ => {}
        }
        if self.box_crowd >= 6 {
            t.push(CrowdedBox);
        }
        if self.close_range {
            t.push(ShooterCloseRange);
        }
        if self.weak_foot_roll {
            t.push(WeakFoot);
        }
        t
    }

    /// Chance-quality multiplier a shot takes from the state: a keeper off
    /// his line and a clear angle help, a smothering defender hurts.
    pub fn xg_multiplier(&self) -> f32 {
        let keeper = if self.keeper_off_line { 1.5 } else { 1.0 };
        // Calibrated with the balance report: the character's goals per season
        // stay at the level of the independent tags (1.125 on `main`).
        keeper * (1.0 + 0.3 * self.angle) * (1.2 - 0.2 * self.pressure)
    }

    /// Defensive-line time pressure (ms) cutting the time a defender takes to
    /// commit: a closer presser commits earlier.
    pub fn commit_shift_ms(&self) -> f32 {
        -250.0 * (self.pressure - 0.4)
    }

    /// Fixture for staging code and tests: the state whose tags are exactly
    /// `tags` (spatial ones), with neutral values elsewhere.
    pub fn with_tags(tags: &[ContextTag]) -> Self {
        use ContextTag::*;
        let has = |t: ContextTag| tags.contains(&t);
        Self {
            pressure: if has(DefenderClosing) { 0.8 } else { 0.3 },
            pressure_side: i8::from(has(DefenderClosing)),
            mate_calls: u8::from(has(TeammateRunning)),
            keeper_off_line: has(KeeperOffLine),
            angle: if has(TightAngle) { 0.2 } else { 0.7 },
            space: if has(OpenSpace) { 0.8 } else { 0.3 },
            line_height: if has(HighDefensiveLine) { 0.8 } else { 0.4 },
            runner_pace: if has(AttackerFast) { 0.8 } else { 0.4 },
            cover: if has(CoverBehind) {
                2
            } else if has(NoCover) {
                0
            } else {
                1
            },
            box_crowd: if has(CrowdedBox) { 7 } else { 3 },
            close_range: has(ShooterCloseRange),
            weak_foot_roll: has(WeakFoot),
            ..Self::default()
        }
    }
}

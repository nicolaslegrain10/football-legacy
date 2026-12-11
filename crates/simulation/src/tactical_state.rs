//! Shared tactical state of a possession (FOO-9).
//!
//! One abstract snapshot of the move the character is about to take part in:
//! who has the ball, in which zone, how hard he is pressed, which teammates
//! call for it and how the opposition is set. No physics: positions are
//! zones and a few levels in 0..1.
//!
//! `build` turns the facts into the context tags the player sees
//! (`tags(situation)`); the QTE staging reads those same tags, plus the side
//! the presser comes from, and `resolve` reads the chance quality
//! (`xg_multiplier`). A tag is always "level above 0.5", so the frequency of
//! each tag in a situation is the one given to `level`, shifted a little by
//! the strength gap between the two units.
//!
//! Determinism: the state is drawn from its own stream
//! (`Rng::stream(cadence_seed, "tactical", [fixture, phase, intervention])`),
//! never from the match stream.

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

/// Abstract snapshot of the possession around an intervention. Levels are in
/// 0..1 and a tag shows when its level is above [`TAG_LEVEL`].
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
    /// Height of the opposition defensive line.
    pub line_height: f32,
    /// Defenders covering behind the first one (0 none, 1, 2 covered).
    pub cover: u8,
    /// How crowded the box is.
    pub crowd: f32,
    /// Free space ahead of the ball carrier.
    pub space: f32,
    /// Shooting angle (0 byline .. 1 central).
    pub angle: f32,
    /// Pace of the runner against the character.
    pub runner_pace: f32,
    /// The opposition keeper is off his line.
    pub keeper_off_line: bool,
    /// The shooter is close to goal.
    pub close_range: bool,
    /// Mean pressure and mean angle drawn for the situation: the chance
    /// multiplier is centred on them so that it is neutral on average.
    #[serde(default = "default_pressure_typical")]
    pub pressure_typical: f32,
    #[serde(default = "default_angle_typical")]
    pub angle_typical: f32,
    /// Roll of a weak-foot moment (applied by `build` only to a one-footed
    /// character in a shooting situation).
    pub weak_foot_roll: bool,
}

fn default_pressure_typical() -> f32 {
    0.5
}

fn default_angle_typical() -> f32 {
    0.65
}

impl Default for TacticalState {
    fn default() -> Self {
        Self {
            attacking: Side::Home,
            zone: BallZone::Midfield,
            pressure: 0.3,
            pressure_side: 0,
            mate_calls: 0,
            line_height: 0.4,
            cover: 1,
            crowd: 0.3,
            space: 0.3,
            angle: 0.7,
            runner_pace: 0.4,
            keeper_off_line: false,
            close_range: false,
            pressure_typical: default_pressure_typical(),
            angle_typical: default_angle_typical(),
            weak_foot_roll: false,
        }
    }
}

/// A level above this shows its tag.
pub const TAG_LEVEL: f32 = 0.5;

/// Maps a uniform draw `u` to a level: above [`TAG_LEVEL`] with probability
/// `p`, and the closer to 0 the draw the higher the level.
fn level(u: f32, p: f32) -> f32 {
    let p = p.clamp(0.01, 0.99);
    let u = u.clamp(0.0, 0.9999);
    if u < p {
        1.0 - 0.5 * u / p
    } else {
        0.5 * (1.0 - u) / (1.0 - p)
    }
}

impl TacticalState {
    /// Builds the state of the move: which side attacks follows from the
    /// situation; each fact is drawn with the frequency the situation calls
    /// for, moved a few points by the strength of the units (a strong defence
    /// presses more, a strong attack finds more runners).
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
        // Positive when the attack is the stronger side. Two real teams are
        // within about 0.2 of each other; a draw shifts by at most 0.12.
        let edge = (attack - defence).clamp(-0.2, 0.2);
        let press_gap = (defence - passing).clamp(-0.2, 0.2);
        let zone = match situation {
            InBoxChance | AerialDuel | KeeperCross | KeeperOneOnOne | Penalty | PenaltyAgainst
            | KeeperShot | CrossIncoming => BallZone::Box,
            EdgeOfBox | ShotToBlock | ThroughBallDefence | Counterattack => BallZone::FinalThird,
            AttackerDribbling => BallZone::Midfield,
            PressingTrigger | KeeperDistribution => BallZone::OwnHalf,
        };
        // Draws, always in the same order whatever the situation.
        let u_pressure = r.f32();
        let u_space_free = r.f32();
        let u_space_mirror = r.chance(0.3);
        let u_mates = r.f32();
        let u_line = r.f32();
        let u_cover = r.f32();
        let u_pace = r.f32();
        let u_crowd = r.f32();
        let u_tight = r.f32();
        let keeper_roll = r.f32();
        let close_roll = r.f32();
        let weak_foot_roll = r.chance(0.2);
        let side = if r.chance(0.5) { -1 } else { 1 };

        let p_closing = match situation {
            InBoxChance => 0.55,
            EdgeOfBox | CrossIncoming => 0.5,
            _ => 0.45,
        };
        let pressure = level(u_pressure - 0.6 * press_gap, p_closing);
        // Space and pressure are linked (a smothered carrier has no room)
        // without changing how often each tag shows.
        let u_space = if u_space_mirror {
            1.0 - u_pressure
        } else {
            u_space_free
        };
        let p_open = match situation {
            Counterattack => 0.7,
            EdgeOfBox => 0.25,
            _ => 0.4,
        };
        let space = level(u_space + 0.4 * press_gap, p_open);
        let p_mates = match situation {
            Counterattack => 0.5,
            EdgeOfBox => 0.45,
            InBoxChance => 0.4,
            _ => 0.35,
        };
        let mates = level(u_mates - 0.6 * edge, p_mates);
        let mate_calls = if mates > TAG_LEVEL {
            1 + (((mates - TAG_LEVEL) * 4.0).floor() as u8).min(2)
        } else {
            0
        };
        let line_height = level(u_line - 0.6 * edge, 0.5);
        let cover = {
            let c = u_cover + 0.6 * edge;
            if c < 0.4 {
                2
            } else if c < 0.64 {
                0
            } else {
                1
            }
        };
        let p_fast = if situation == KeeperOneOnOne {
            0.4
        } else {
            0.35
        };
        let runner_pace = level(u_pace - 0.6 * edge, p_fast);
        let crowd = level(u_crowd, 0.5);
        let p_tight = if situation == InBoxChance { 0.25 } else { 0.15 };
        let angle = 1.0 - level(u_tight, p_tight);
        let p_keeper = match situation {
            Counterattack => 0.15,
            InBoxChance => 0.2,
            EdgeOfBox => 0.12,
            _ => 0.1,
        };
        let close_range = match situation {
            KeeperOneOnOne => true,
            ShotToBlock | KeeperShot => close_roll < 0.35,
            _ => false,
        };
        Self {
            attacking,
            zone,
            pressure,
            pressure_side: if pressure > 0.3 { side } else { 0 },
            mate_calls,
            line_height,
            cover,
            crowd,
            space,
            angle,
            runner_pace,
            keeper_off_line: keeper_roll < p_keeper,
            close_range,
            // Mean of `level(u, p)` is 0.25 + 0.5 p, and the angle is 1 - level.
            pressure_typical: 0.25 + 0.5 * p_closing,
            angle_typical: 0.75 - 0.5 * p_tight,
            weak_foot_roll,
        }
    }

    /// Spatial and tactical context tags this state shows for `situation`.
    /// These are the tags of the view and the ones the QTE staging reads.
    pub fn tags(&self, situation: SituationKind) -> Vec<ContextTag> {
        use ContextTag::*;
        use SituationKind::*;
        let mut t = Vec::new();
        let closing = self.pressure > TAG_LEVEL;
        let fast = self.runner_pace > TAG_LEVEL;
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
                if self.space > TAG_LEVEL {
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
                if self.angle < TAG_LEVEL {
                    t.push(TightAngle);
                }
                if self.keeper_off_line {
                    t.push(KeeperOffLine);
                }
            }
            Counterattack => {
                if self.space > TAG_LEVEL {
                    t.push(OpenSpace);
                }
                if self.mate_calls > 0 {
                    t.push(TeammateRunning);
                }
                if self.line_height > TAG_LEVEL {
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
                if fast {
                    t.push(AttackerFast);
                }
                match self.cover {
                    2.. => t.push(CoverBehind),
                    0 => t.push(NoCover),
                    _ => {}
                }
            }
            AerialDuel | KeeperCross => {
                if self.crowd > TAG_LEVEL {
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
                if fast {
                    t.push(AttackerFast);
                }
            }
            Penalty | PressingTrigger | PenaltyAgainst | KeeperDistribution => {}
        }
        t
    }

    /// Chance-quality multiplier a shot takes from the state. A keeper off
    /// his line is worth 50 %; the angle and the pressure move it by a few
    /// points around 1, measured from what is typical for the situation
    /// (`angle_typical`, `pressure_typical`), so that on average it matches
    /// the flat 1.5 keeper factor the engine used before the shared state.
    pub fn xg_multiplier(&self) -> f32 {
        let keeper = if self.keeper_off_line { 1.5 } else { 1.0 };
        keeper
            * (1.0 + 0.15 * (self.pressure_typical - self.pressure))
            * (1.0 + 0.2 * (self.angle - self.angle_typical))
    }

    /// State of a pending intervention saved before the state existed: the
    /// facts the player was shown (its tags) are kept, the others are neutral.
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
            crowd: if has(CrowdedBox) { 0.8 } else { 0.3 },
            close_range: has(ShooterCloseRange),
            weak_foot_roll: has(WeakFoot),
            ..Self::default()
        }
    }
}

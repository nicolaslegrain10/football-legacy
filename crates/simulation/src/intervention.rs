//! Interventions: context → analysis → choice → QTE → resolution.
//!
//! Resolution combines tactical fitness of the choice, character skills,
//! QTE execution quality, opposition, fatigue, pressure and controlled
//! randomness. A perfect QTE never guarantees a goal; a failed one is not
//! always a disaster.

use crate::data::{Balancing, GameData};
use crate::match_engine::{w_defender, w_shooter, MatchSession, Players, ShotOrigin, Unit};
use fl_domain::career::Difficulty;
use fl_domain::matchday::*;
use fl_domain::player::{Player, Position};
use fl_domain::{Attr, PlayerId};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PendingIntervention {
    pub view: Intervention,
    pub side: Side,
    pub passer: Option<PlayerId>,
    pub keeper_zone: u8,
    pub def_strength: f32,
    pub keeper_strength: f32,
    pub fitness: Vec<(ActionKind, f32)>,
}

pub fn qte_for(action: ActionKind) -> Option<QteKind> {
    use ActionKind::*;
    match action {
        Shoot | ControlAndShoot => Some(QteKind::Strike),
        FirstTimeShot | Header => Some(QteKind::Contact),
        PenaltyKick => Some(QteKind::Penalty),
        Press => Some(QteKind::Timing),
        Dribble => Some(QteKind::Sequence),
        ThroughBall => Some(QteKind::Power),
        KeepBall | SquarePass | HoldPosition | HoldShape => None,
        SlidingTackle | Intercept | ClearHeader | BlockShot | RushOut | Claim | Punch => {
            Some(QteKind::Timing)
        }
        StandingTackle => Some(QteKind::Sequence),
        Dive => Some(QteKind::Direction),
        QuickThrow | LongKick => Some(QteKind::Power),
        Jockey | TrackRunner | BoxOut | CloseDown | StayCentral | SlowDown => None,
    }
}

fn base_choices(s: SituationKind) -> &'static [(ActionKind, f32)] {
    use ActionKind::*;
    match s {
        SituationKind::EdgeOfBox => &[
            (Shoot, 0.5),
            (ThroughBall, 0.45),
            (Dribble, 0.45),
            (KeepBall, 0.5),
        ],
        SituationKind::InBoxChance => &[
            (FirstTimeShot, 0.6),
            (ControlAndShoot, 0.6),
            (SquarePass, 0.45),
            (Dribble, 0.35),
        ],
        SituationKind::Counterattack => &[
            (Dribble, 0.55),
            (ThroughBall, 0.5),
            (Shoot, 0.35),
            (KeepBall, 0.35),
        ],
        SituationKind::CrossIncoming => {
            &[(Header, 0.6), (FirstTimeShot, 0.4), (HoldPosition, 0.35)]
        }
        SituationKind::Penalty => &[(PenaltyKick, 1.0)],
        SituationKind::PressingTrigger => &[(Press, 0.55), (HoldShape, 0.5)],
        SituationKind::AttackerDribbling => {
            &[(StandingTackle, 0.55), (SlidingTackle, 0.4), (Jockey, 0.55)]
        }
        SituationKind::ThroughBallDefence => &[(Intercept, 0.55), (TrackRunner, 0.5)],
        SituationKind::AerialDuel => &[(ClearHeader, 0.6), (BoxOut, 0.45)],
        SituationKind::ShotToBlock => &[(BlockShot, 0.6), (CloseDown, 0.45)],
        SituationKind::KeeperShot => &[(Dive, 0.7), (StayCentral, 0.4)],
        SituationKind::KeeperOneOnOne => &[(RushOut, 0.6), (Dive, 0.45)],
        SituationKind::KeeperCross => &[(Claim, 0.55), (Punch, 0.55)],
        SituationKind::PenaltyAgainst => &[(Dive, 1.0)],
        SituationKind::KeeperDistribution => {
            &[(QuickThrow, 0.55), (LongKick, 0.5), (SlowDown, 0.5)]
        }
    }
}

fn fitness(action: ActionKind, base: f32, tags: &[ContextTag]) -> f32 {
    use ActionKind::*;
    use ContextTag::*;
    let has = |t: ContextTag| tags.contains(&t);
    let mut f = base;
    match action {
        Shoot | FirstTimeShot => {
            if has(KeeperOffLine) {
                f += 0.2;
            }
            if has(DefenderClosing) {
                f += if action == FirstTimeShot { 0.15 } else { -0.15 };
            }
            if has(TightAngle) {
                f -= 0.2;
            }
            if has(WeakFoot) {
                f -= 0.1;
            }
        }
        ControlAndShoot => {
            if has(DefenderClosing) {
                f -= 0.25;
            }
            if has(OpenSpace) {
                f += 0.15;
            }
            if has(TightAngle) {
                f -= 0.15;
            }
        }
        ThroughBall | SquarePass => {
            if has(TeammateRunning) {
                f += 0.3;
            } else {
                f -= 0.2;
            }
            if has(HighDefensiveLine) && action == ThroughBall {
                f += 0.15;
            }
        }
        Dribble => {
            if has(OpenSpace) {
                f += 0.2;
            }
            if has(DefenderClosing) {
                f -= 0.15;
            }
            if has(KeeperOffLine) {
                f += 0.1;
            }
            if has(Tired) {
                f -= 0.15;
            }
        }
        KeepBall | HoldShape => {
            if has(TeamWinning) && has(LateInGame) {
                f += 0.3;
            }
            if has(TeamLosing) && has(LateInGame) {
                f -= 0.25;
            }
        }
        Press => {
            if has(Tired) {
                f -= 0.2;
            }
            if has(TeamLosing) {
                f += 0.2;
            }
        }
        Header | HoldPosition | PenaltyKick => {}
        SlidingTackle => {
            if has(CoverBehind) {
                f += 0.2;
            }
            if has(NoCover) {
                f -= 0.25;
            }
        }
        StandingTackle => {
            if has(AttackerFast) {
                f -= 0.15;
            }
        }
        Jockey => {
            if has(NoCover) {
                f += 0.2;
            }
            if has(AttackerFast) {
                f += 0.1;
            }
        }
        Intercept => {
            if has(AttackerFast) {
                f += 0.15;
            }
            if has(CoverBehind) {
                f += 0.1;
            }
        }
        TrackRunner => {
            if has(AttackerFast) {
                f -= 0.15;
            }
        }
        ClearHeader => {
            if has(CrowdedBox) {
                f += 0.15;
            }
        }
        BoxOut => {
            if has(CrowdedBox) {
                f -= 0.1;
            }
        }
        BlockShot => {
            if has(ShooterCloseRange) {
                f += 0.2;
            }
        }
        CloseDown => {
            if !has(ShooterCloseRange) {
                f += 0.15;
            }
        }
        Claim => {
            if has(CrowdedBox) {
                f -= 0.2;
            }
        }
        Punch => {
            if has(CrowdedBox) {
                f += 0.2;
            }
        }
        RushOut => {
            if has(ShooterCloseRange) {
                f += 0.15;
            }
        }
        QuickThrow => {
            if has(TeamLosing) {
                f += 0.25;
            }
        }
        SlowDown => {
            if has(TeamWinning) && has(LateInGame) {
                f += 0.3;
            }
        }
        Dive | StayCentral | LongKick => {}
    }
    f.clamp(0.05, 1.0)
}

pub fn action_skill(p: &Player, action: ActionKind, situation: SituationKind) -> f32 {
    use ActionKind::*;
    use Attr::*;
    let long = if situation == SituationKind::EdgeOfBox {
        0.25
    } else {
        0.05
    };
    match action {
        Shoot => p.attributes.weighted(&[
            (Finishing, 0.45),
            (Composure, 0.2),
            (Technique, 0.15),
            (LongShots, long),
        ]),
        FirstTimeShot => p.attributes.weighted(&[
            (Finishing, 0.45),
            (Reactions, 0.2),
            (Technique, 0.2),
            (Composure, 0.15),
        ]),
        ControlAndShoot => p.attributes.weighted(&[
            (Finishing, 0.4),
            (BallControl, 0.25),
            (Composure, 0.25),
            (Technique, 0.1),
        ]),
        Header => p.attributes.weighted(&[
            (Heading, 0.5),
            (Positioning, 0.2),
            (Strength, 0.15),
            (Reactions, 0.15),
        ]),
        ThroughBall => p.attributes.weighted(&[
            (Vision, 0.4),
            (ShortPassing, 0.3),
            (Technique, 0.15),
            (Creativity, 0.15),
        ]),
        SquarePass => {
            p.attributes
                .weighted(&[(ShortPassing, 0.5), (Vision, 0.3), (Composure, 0.2)])
        }
        Dribble => p.attributes.weighted(&[
            (Dribbling, 0.45),
            (Agility, 0.2),
            (Acceleration, 0.15),
            (Balance, 0.1),
            (Technique, 0.1),
        ]),
        KeepBall => p
            .attributes
            .weighted(&[(BallControl, 0.4), (Strength, 0.3), (Composure, 0.3)]),
        Press => p.attributes.weighted(&[
            (Stamina, 0.3),
            (Acceleration, 0.3),
            (Anticipation, 0.2),
            (Determination, 0.2),
        ]),
        HoldShape | HoldPosition => {
            p.attributes
                .weighted(&[(Positioning, 0.5), (Concentration, 0.3), (Teamwork, 0.2)])
        }
        PenaltyKick => {
            p.attributes
                .weighted(&[(Penalties, 0.5), (Composure, 0.3), (PressureHandling, 0.2)])
        }
        SlidingTackle => {
            p.attributes
                .weighted(&[(Tackling, 0.5), (Acceleration, 0.2), (Anticipation, 0.3)])
        }
        StandingTackle => {
            p.attributes
                .weighted(&[(Tackling, 0.5), (Strength, 0.25), (Positioning, 0.25)])
        }
        Jockey => {
            p.attributes
                .weighted(&[(Positioning, 0.4), (Agility, 0.3), (Concentration, 0.3)])
        }
        Intercept => p.attributes.weighted(&[
            (Interceptions, 0.5),
            (Anticipation, 0.3),
            (Acceleration, 0.2),
        ]),
        TrackRunner => p
            .attributes
            .weighted(&[(Speed, 0.4), (Positioning, 0.3), (Stamina, 0.3)]),
        ClearHeader => {
            p.attributes
                .weighted(&[(Heading, 0.5), (Strength, 0.3), (Positioning, 0.2)])
        }
        BoxOut => p
            .attributes
            .weighted(&[(Strength, 0.5), (Positioning, 0.5)]),
        BlockShot => {
            p.attributes
                .weighted(&[(Positioning, 0.4), (Reactions, 0.3), (Determination, 0.3)])
        }
        CloseDown => p.attributes.weighted(&[
            (Acceleration, 0.4),
            (Positioning, 0.3),
            (Concentration, 0.3),
        ]),
        Dive => p
            .attributes
            .weighted(&[(GkReflexes, 0.5), (GkReading, 0.3), (GkPositioning, 0.2)]),
        StayCentral => p
            .attributes
            .weighted(&[(GkPositioning, 0.6), (GkHandling, 0.4)]),
        RushOut => p
            .attributes
            .weighted(&[(GkRushingOut, 0.5), (GkOneOnOne, 0.5)]),
        Claim => p
            .attributes
            .weighted(&[(GkHandling, 0.5), (GkRushingOut, 0.3), (Strength, 0.2)]),
        Punch => p
            .attributes
            .weighted(&[(GkRushingOut, 0.4), (Strength, 0.3), (GkReading, 0.3)]),
        QuickThrow | LongKick => p
            .attributes
            .weighted(&[(GkDistribution, 0.6), (Vision, 0.4)]),
        SlowDown => p
            .attributes
            .weighted(&[(Composure, 0.5), (GkDistribution, 0.5)]),
    }
}

pub fn build(
    s: &mut MatchSession,
    id: u32,
    situation: SituationKind,
    my_side: Side,
    players: &Players,
    passer: Option<PlayerId>,
    _bal: &Balancing,
) -> PendingIntervention {
    use ContextTag::*;
    let me = s.protagonist.expect("intervention requires a protagonist");
    let minute = s.minute();
    let mut tags = Vec::new();
    let r = &mut s.rng;
    match situation {
        SituationKind::EdgeOfBox => {
            if r.chance(0.5) {
                tags.push(DefenderClosing);
            }
            if r.chance(0.45) {
                tags.push(TeammateRunning);
            }
            if r.chance(0.12) {
                tags.push(KeeperOffLine);
            }
            if r.chance(0.25) {
                tags.push(OpenSpace);
            }
        }
        SituationKind::InBoxChance => {
            if r.chance(0.55) {
                tags.push(DefenderClosing);
            }
            if r.chance(0.4) {
                tags.push(TeammateRunning);
            }
            if r.chance(0.25) {
                tags.push(TightAngle);
            }
            if r.chance(0.2) {
                tags.push(KeeperOffLine);
            }
        }
        SituationKind::Counterattack => {
            if r.chance(0.7) {
                tags.push(OpenSpace);
            }
            if r.chance(0.5) {
                tags.push(TeammateRunning);
            }
            if r.chance(0.5) {
                tags.push(HighDefensiveLine);
            }
            if r.chance(0.15) {
                tags.push(KeeperOffLine);
            }
        }
        SituationKind::CrossIncoming => {
            if r.chance(0.5) {
                tags.push(DefenderClosing);
            }
        }
        SituationKind::AttackerDribbling | SituationKind::ThroughBallDefence => {
            if r.chance(0.35) {
                tags.push(AttackerFast);
            }
            if r.chance(0.4) {
                tags.push(CoverBehind);
            } else if r.chance(0.4) {
                tags.push(NoCover);
            }
        }
        SituationKind::AerialDuel | SituationKind::KeeperCross => {
            if r.chance(0.5) {
                tags.push(CrowdedBox);
            }
        }
        SituationKind::ShotToBlock | SituationKind::KeeperShot => {
            if r.chance(0.35) {
                tags.push(ShooterCloseRange);
            }
        }
        SituationKind::KeeperOneOnOne => {
            tags.push(ShooterCloseRange);
            if r.chance(0.4) {
                tags.push(AttackerFast);
            }
        }
        SituationKind::Penalty
        | SituationKind::PressingTrigger
        | SituationKind::PenaltyAgainst
        | SituationKind::KeeperDistribution => {}
    }
    let foot_roll = s.rng.chance(0.2);
    let p = &players[&me];
    if foot_roll
        && p.foot != fl_domain::player::Foot::Both
        && matches!(
            situation,
            SituationKind::EdgeOfBox | SituationKind::InBoxChance
        )
    {
        tags.push(WeakFoot);
    }
    if s.on_pitch_fatigue(me) > 60.0 {
        tags.push(Tired);
    }
    if minute as f32 > s.total_minutes as f32 * 0.75 {
        tags.push(LateInGame);
    }
    let diff = s.goals[my_side.idx()] as i32 - s.goals[my_side.other().idx()] as i32;
    if diff < 0 {
        tags.push(TeamLosing);
    } else if diff > 0 {
        tags.push(TeamWinning);
    }
    if matches!(
        situation,
        SituationKind::Penalty | SituationKind::PenaltyAgainst
    ) || (tags.contains(&LateInGame) && diff.abs() <= 1)
    {
        tags.push(CrowdPressure);
    }

    let opp_side = my_side.other();
    let teammate = {
        let cands: Vec<(PlayerId, f32)> = s.sides[my_side.idx()]
            .on_pitch
            .iter()
            .filter(|o| o.id != me)
            .map(|o| (o.id, w_shooter(o.slot)))
            .collect();
        let ws: Vec<f32> = cands.iter().map(|c| c.1).collect();
        s.rng.weighted_index(&ws).map(|i| cands[i].0)
    };
    let opponent = {
        let cands: Vec<(PlayerId, f32)> = s.sides[opp_side.idx()]
            .on_pitch
            .iter()
            .map(|o| {
                (
                    o.id,
                    if situation == SituationKind::Penalty {
                        if o.slot == Position::Gk {
                            1.0
                        } else {
                            0.0
                        }
                    } else if situation.is_defensive() {
                        w_shooter(o.slot)
                    } else {
                        w_defender(o.slot)
                    },
                )
            })
            .collect();
        let ws: Vec<f32> = cands.iter().map(|c| c.1).collect();
        s.rng.weighted_index(&ws).map(|i| cands[i].0)
    };
    let show_hint = matches!(
        s.settings.difficulty,
        Difficulty::Narrative | Difficulty::Accessible
    );
    let fit: Vec<(ActionKind, f32)> = base_choices(situation)
        .iter()
        .map(|(a, b)| (*a, fitness(*a, *b, &tags)))
        .collect();
    let choices = fit
        .iter()
        .map(|(a, f)| ChoiceView {
            action: *a,
            qte: qte_for(*a),
            hint: show_hint.then_some(*f),
        })
        .collect();
    let keeper_zone = s
        .rng
        .weighted_index(&[0.1, 0.06, 0.1, 0.28, 0.18, 0.28])
        .unwrap_or(4) as u8;
    // Strength of the opposition facing the character in this action.
    let def_strength = if situation.is_defensive() {
        s.unit(opp_side, players, Unit::Attack)
    } else {
        s.unit(opp_side, players, Unit::Defense)
    };
    let keeper_strength = s.sides[opp_side.idx()]
        .on_pitch
        .iter()
        .find(|o| o.slot == Position::Gk)
        .map(|o| {
            players[&o.id]
                .attributes
                .weighted(Position::Gk.key_attributes())
        })
        .unwrap_or(0.1);
    let team_mate_for_view =
        if tags.contains(&TeammateRunning) || situation == SituationKind::InBoxChance {
            teammate
        } else {
            None
        };
    PendingIntervention {
        view: Intervention {
            id,
            minute,
            situation,
            tags,
            teammate: team_mate_for_view.or(teammate),
            opponent,
            choices,
            chosen: None,
            qte: None,
        },
        side: my_side,
        passer,
        keeper_zone,
        def_strength,
        keeper_strength,
        fitness: fit,
    }
}

fn difficulty_factor(d: Difficulty) -> f32 {
    match d {
        Difficulty::Narrative => 2.0,
        Difficulty::Accessible => 1.5,
        Difficulty::Standard => 1.0,
        Difficulty::Simulation => 0.85,
        Difficulty::Expert => 0.7,
    }
}

pub fn make_qte(s: &mut MatchSession, kind: QteKind, skill: f32, pressure: f32) -> QteSpec {
    let mut factor = difficulty_factor(s.settings.difficulty);
    if s.settings.qte_assist {
        factor *= 1.4;
    }
    let difficulty = (0.35 + pressure * 0.3 - (skill - 0.45) * 0.6).clamp(0.05, 0.95);
    let window = (95.0 * factor * (1.25 - difficulty * 0.6)).round() as u32;
    let seq_len = 3 + (difficulty * 3.0).round() as usize;
    let keys = [QteKey::Up, QteKey::Down, QteKey::Left, QteKey::Right];
    let sequence = (0..seq_len)
        .map(|_| *s.rng.pick(&keys).expect("non-empty"))
        .collect();
    let target_power = s.rng.range_f32(0.5, 0.82);
    QteSpec {
        kind,
        difficulty,
        window_ms: window.max(30),
        duration_ms: match kind {
            QteKind::Timing => (1500.0 - difficulty * 500.0) as u32,
            QteKind::Sequence => {
                (1100.0 * seq_len as f32 * factor.min(1.5) / (0.8 + difficulty)) as u32
            }
            QteKind::Direction | QteKind::Strike | QteKind::Penalty => {
                (3200.0 * factor.min(1.5)) as u32
            }
            QteKind::Power => (1600.0 - difficulty * 400.0) as u32,
            // Flight time of the incoming ball.
            QteKind::Contact => (1500.0 - difficulty * 500.0) as u32,
        },
        sequence,
        target_power,
        drift: (0.12 + difficulty * 0.35) / factor.sqrt(),
        untimed: s.settings.untimed_qte,
        charge_ms: match kind {
            QteKind::Strike | QteKind::Penalty => {
                ((1100.0 - difficulty * 300.0) * factor.min(1.5)) as u32
            }
            _ => 0,
        },
    }
}

/// Adapts a generic QTE to the gesture: a placed shot asks for less power
/// and a steadier aim than a strike from distance; a penalty taker only
/// fights his nerves. Consumes no randomness.
fn contextualise(spec: &mut QteSpec, action: ActionKind) {
    // `target_power` is drawn in 0.5..0.82 by `make_qte`.
    let t = ((spec.target_power - 0.5) / 0.32).clamp(0.0, 1.0);
    match action {
        ActionKind::ControlAndShoot => {
            spec.target_power = 0.42 + t * 0.18;
            spec.drift *= 0.7;
        }
        ActionKind::Shoot => spec.target_power = 0.64 + t * 0.18,
        ActionKind::PenaltyKick => {
            spec.target_power = 0.55 + t * 0.2;
            spec.drift *= 0.5;
        }
        _ => {}
    }
}

/// What the engine reads from a measured shot.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Measured {
    /// Execution quality 0..1.
    pub quality: f32,
    /// Goal zone 0..5 (top row L,C,R then bottom row L,C,R), when aimed.
    pub zone: Option<u8>,
    /// False when the ball leaves the frame: the shot is necessarily wide.
    pub on_target: bool,
    /// Distance of the ball from the goal centre, 0 (centre) .. 1 (corner).
    pub placement: Option<f32>,
    /// Penalty: the goalkeeper read the aim and dives on it.
    pub keeper_read: bool,
}

impl Measured {
    /// Quality-only execution (auto modes, QTE kinds without aim).
    pub fn plain(quality: f32, zone: Option<u8>) -> Self {
        Self {
            quality,
            zone,
            on_target: true,
            placement: None,
            keeper_read: false,
        }
    }
}

/// How far up (goal heights) an over-hit ball rises per unit of excess power.
const OVER_HIT_RISE: f32 = 1.6;
/// How far wide (goal widths) a late contact pushes the ball per window.
const LATE_CONTACT_DRIFT: f32 = 0.12;
/// How far up (goal heights) an early contact lifts the ball per window.
const EARLY_CONTACT_LIFT: f32 = 0.18;

fn zone_of(x: f32, y: f32) -> u8 {
    let col = ((x.clamp(0.0, 0.999)) * 3.0) as u8;
    let row = ((y.clamp(0.0, 0.999)) * 2.0) as u8;
    row * 3 + col
}

fn placement_of(x: f32, y: f32) -> f32 {
    let dx = (x.clamp(0.0, 1.0) - 0.5) / 0.5;
    let dy = (y.clamp(0.0, 1.0) - 0.5) / 0.5;
    (dx.hypot(dy) / std::f32::consts::SQRT_2).clamp(0.0, 1.0)
}

fn in_frame(x: f32, y: f32) -> bool {
    (0.0..=1.0).contains(&x) && (0.0..=1.0).contains(&y)
}

fn power_quality(spec: &QteSpec, power: f32) -> f32 {
    let tol = spec.window_ms.max(1) as f32 / 1000.0; // window reused as tolerance (‰ of power)
    let err = (power.clamp(0.0, 1.0) - spec.target_power).abs();
    if err <= tol {
        1.0 - 0.15 * err / tol.max(1e-3)
    } else {
        (0.85 - (err - tol) * 3.0).max(0.0)
    }
}

fn timing_quality(spec: &QteSpec, error_ms: i32) -> f32 {
    let w = spec.window_ms.max(1) as f32;
    let e = error_ms.unsigned_abs() as f32;
    if e <= w {
        1.0 - 0.15 * e / w
    } else {
        (0.85 - (e - w) / (2.5 * w)).max(0.0)
    }
}

/// Where an over-hit ball ends up: excess power above the tolerated band
/// lifts it towards (and over) the crossbar.
fn over_hit(spec: &QteSpec, power: f32, aim_y: f32) -> f32 {
    let tol = spec.window_ms.max(1) as f32 / 1000.0;
    let excess = (power.clamp(0.0, 1.0) - (spec.target_power + tol)).max(0.0);
    aim_y - excess * OVER_HIT_RISE
}

/// Milliseconds an aim must stay still before a goalkeeper of this
/// strength (0..1) reads it.
pub fn keeper_read_ms(keeper_strength: f32) -> u32 {
    (700.0 + (1.0 - keeper_strength.clamp(0.0, 1.0)) * 900.0) as u32
}

/// Turn a raw measurement into everything resolution needs. `action` tells
/// a header (aimed low) from a volley; `keeper_strength` drives the reading
/// of a penalty.
pub fn measure(
    spec: &QteSpec,
    action: ActionKind,
    input: &QteInput,
    keeper_strength: f32,
) -> Result<Measured, String> {
    let q = quality(spec, input)?;
    let finish = |x: f32, y: f32, q: f32, keeper_read: bool| {
        let on_target = in_frame(x, y);
        Measured {
            // A ball sent off target is never a good execution.
            quality: if on_target { q } else { q.min(0.3) },
            zone: Some(zone_of(x, y)),
            on_target,
            placement: Some(placement_of(x, y)),
            keeper_read: keeper_read && on_target,
        }
    };
    Ok(match *input {
        QteInput::Strike {
            aim_x,
            aim_y,
            power,
        } => finish(aim_x, over_hit(spec, power, aim_y), q, false),
        QteInput::Penalty {
            aim_x,
            aim_y,
            power,
            still_ms,
        } => {
            // Untimed (accessibility) mode removes the mind game.
            let read = !spec.untimed && still_ms >= keeper_read_ms(keeper_strength);
            finish(aim_x, over_hit(spec, power, aim_y), q, read)
        }
        QteInput::Contact { error_ms, aim_x } => {
            let w = spec.window_ms.max(1) as f32;
            let early = (error_ms.min(0) as f32 / w).max(-6.0);
            let late = (error_ms.max(0) as f32 / w).min(6.0);
            let base_y = if action == ActionKind::Header {
                0.78
            } else {
                0.6
            };
            let side = if aim_x < 0.5 { -1.0 } else { 1.0 };
            let x = aim_x + side * late * LATE_CONTACT_DRIFT;
            let y = base_y + early * EARLY_CONTACT_LIFT;
            finish(x, y, q, false)
        }
        QteInput::Direction { zone, .. } => Measured::plain(q, Some(zone)),
        _ => Measured::plain(q, None),
    })
}

/// Convert a raw UI measurement into an execution quality 0..1.
pub fn quality(spec: &QteSpec, input: &QteInput) -> Result<f32, String> {
    // Reject non-finite measurements: NaN would poison results and saves.
    let finite = match input {
        QteInput::Direction { offset, .. } => offset.is_finite(),
        QteInput::Power { power } => power.is_finite(),
        QteInput::Strike {
            aim_x,
            aim_y,
            power,
        }
        | QteInput::Penalty {
            aim_x,
            aim_y,
            power,
            ..
        } => aim_x.is_finite() && aim_y.is_finite() && power.is_finite(),
        QteInput::Contact { aim_x, .. } => aim_x.is_finite(),
        _ => true,
    };
    if !finite {
        return Err("non-finite QTE measurement".into());
    }
    // The side aimed on a contact is a fraction of the goal width.
    if let QteInput::Contact { aim_x, .. } = input {
        if !(0.0..=1.0).contains(aim_x) {
            return Err("contact aim outside the goal width".into());
        }
    }
    let q = match (spec.kind, input) {
        (QteKind::Timing, QteInput::Timing { error_ms }) => timing_quality(spec, *error_ms),
        (QteKind::Contact, QteInput::Contact { error_ms, .. }) => timing_quality(spec, *error_ms),
        (QteKind::Strike, QteInput::Strike { power, .. })
        | (QteKind::Penalty, QteInput::Penalty { power, .. }) => power_quality(spec, *power),
        (QteKind::Direction, QteInput::Direction { zone, offset }) => {
            if *zone > 5 {
                return Err("invalid zone".into());
            }
            (1.0 - offset.clamp(0.0, 1.0)).powf(1.2)
        }
        (
            QteKind::Sequence,
            QteInput::Sequence {
                correct,
                total,
                elapsed_ms,
            },
        ) => {
            if *total == 0 || correct > total {
                return Err("invalid sequence result".into());
            }
            let base = *correct as f32 / *total as f32;
            let late = !spec.untimed && *elapsed_ms > spec.duration_ms;
            if late {
                base * 0.6
            } else {
                base
            }
        }
        (QteKind::Power, QteInput::Power { power }) => power_quality(spec, *power),
        (_, QteInput::Auto) => return Err("auto handled by engine".into()),
        _ => return Err("QTE input does not match the QTE kind".into()),
    };
    Ok(q.clamp(0.0, 1.0))
}

pub fn grade(q: f32) -> ExecutionGrade {
    if q >= 0.9 {
        ExecutionGrade::Perfect
    } else if q >= 0.7 {
        ExecutionGrade::Good
    } else if q >= 0.45 {
        ExecutionGrade::Average
    } else if q >= 0.2 {
        ExecutionGrade::Poor
    } else {
        ExecutionGrade::Missed
    }
}

fn pressure(p: &PendingIntervention) -> f32 {
    let mut x = 0.0;
    if p.view.tags.contains(&ContextTag::CrowdPressure) {
        x += 0.5;
    }
    if p.view.tags.contains(&ContextTag::DefenderClosing) {
        x += 0.3;
    }
    if p.view.tags.contains(&ContextTag::Tired) {
        x += 0.2;
    }
    x
}

/// Player picks an action. Returns Ok(true) if a QTE must now be played.
pub fn choose(s: &mut MatchSession, action: ActionKind, players: &Players) -> Result<bool, String> {
    let pending = s.pending.as_ref().ok_or("no pending intervention")?;
    if pending.view.chosen.is_some() {
        return Err("action already chosen".into());
    }
    if !pending.fitness.iter().any(|(a, _)| *a == action) {
        return Err("action not available in this situation".into());
    }
    let me = s.protagonist.expect("pending implies protagonist");
    let skill = action_skill(&players[&me], action, pending.view.situation);
    let pr = pressure(pending);
    match qte_for(action) {
        Some(kind) => {
            let mut spec = make_qte(s, kind, skill, pr);
            contextualise(&mut spec, action);
            let p = s.pending.as_mut().expect("checked");
            p.view.chosen = Some(action);
            p.view.qte = Some(spec);
            Ok(true)
        }
        None => {
            let q = auto_quality(s, skill);
            resolve(s, action, Measured::plain(q, None), players);
            Ok(false)
        }
    }
}

pub fn submit(s: &mut MatchSession, input: &QteInput, players: &Players) -> Result<(), String> {
    let pending = s.pending.as_ref().ok_or("no pending intervention")?;
    let action = pending.view.chosen.ok_or("choose an action first")?;
    let spec = pending.view.qte.clone().ok_or("no QTE pending")?;
    let me = s.protagonist.expect("pending implies protagonist");
    let m = match input {
        QteInput::Auto => {
            let skill = action_skill(&players[&me], action, pending.view.situation);
            Measured::plain(auto_quality(s, skill), None)
        }
        other => measure(&spec, action, other, pending.keeper_strength)?,
    };
    resolve(s, action, m, players);
    Ok(())
}

/// Attribute-driven execution used by accessibility modes and auto-simulation.
/// Calibrated slightly below a good human execution, but never punitive.
pub fn auto_quality(s: &mut MatchSession, skill: f32) -> f32 {
    (0.42 + skill * 0.45 + s.rng.normal() * 0.12).clamp(0.05, 0.95)
}

/// Character decides alone (auto-sim): best fitness weighted by skill.
pub fn auto_resolve(s: &mut MatchSession, players: &Players) {
    let Some(p) = s.pending.clone() else { return };
    let me = s.protagonist.expect("pending implies protagonist");
    let action = p.view.chosen.unwrap_or_else(|| {
        p.fitness
            .iter()
            .map(|(a, f)| {
                (
                    *a,
                    f + action_skill(&players[&me], *a, p.view.situation) * 0.5,
                )
            })
            .max_by(|a, b| a.1.total_cmp(&b.1))
            .map(|x| x.0)
            .unwrap_or(ActionKind::KeepBall)
    });
    let skill = action_skill(&players[&me], action, p.view.situation);
    let q = auto_quality(s, skill);
    let zone = if action == ActionKind::Dive {
        Some(s.rng.range_u32(0, 5) as u8)
    } else if matches!(
        action,
        ActionKind::ControlAndShoot | ActionKind::PenaltyKick
    ) {
        // Same zones as before the gesture QTEs (FOO-6): auto-sim balance unchanged.
        // Pick a zone avoiding the most likely dive.
        Some(
            s.rng
                .weighted_index(&[1.0, 0.4, 1.0, 0.8, 0.3, 0.8])
                .unwrap_or(0) as u8,
        )
    } else {
        None
    };
    resolve(s, action, Measured::plain(q, zone), players);
}

fn resolve(s: &mut MatchSession, action: ActionKind, m: Measured, players: &Players) {
    use ActionKind::*;
    let (q, zone) = (m.quality, m.zone);
    let p = s.pending.take().expect("resolve requires pending");
    let me = s.protagonist.expect("pending implies protagonist");
    let minute = p.view.minute;
    let me_p = &players[&me];
    let skill = action_skill(me_p, action, p.view.situation);
    let fit = p
        .fitness
        .iter()
        .find(|(a, _)| *a == action)
        .map(|x| x.1)
        .unwrap_or(0.3);
    let fatigue_pen = (s.on_pitch_fatigue(me) - 50.0).max(0.0) / 250.0;
    let press_pen =
        pressure(&p) * (1.0 - me_p.attributes.get(Attr::PressureHandling) / 100.0) * 0.12;
    let side = p.side;
    let bal = &GameData::embedded().balancing;
    // Success index ~0..1.
    let idx = (0.45 * skill + 0.33 * q + 0.22 * fit
        - (p.def_strength - 0.4) * 0.35
        - fatigue_pen
        - press_pen
        + 0.05)
        .clamp(0.02, 0.98);

    let outcome;
    let mut xg_rec = 0.0;
    let mut assisted = None;
    let mut chain: Option<SituationKind> = None;

    if is_defensive_action(action) {
        let (o, x, c) = crate::defending::resolve(s, &p, action, q, zone, skill, idx, players);
        finish_resolution(s, &p, action, q, fit, o, x, None, c, players);
        return;
    }

    let shot = |s: &mut MatchSession,
                base_xg: f32,
                origin: ShotOrigin,
                zone_mult: f32|
     -> (OutcomeKind, f32) {
        let xg = base_xg;
        // Same assist draw whether the shot is on target or not: the passer
        // earns the key pass either way.
        let assist = p.passer.filter(|x| {
            *x != me && origin == ShotOrigin::OpenPlay && s.rng.chance(bal.match_.assist_share)
        });
        if !m.on_target {
            s.record_off_target(side, me, assist, xg, origin, true);
            return (OutcomeKind::Wide, xg);
        }
        let mult = (0.35 + 1.25 * q)
            * (0.6 + 0.8 * skill)
            * (1.2 - p.keeper_strength * 0.5)
            * (0.75 + 0.5 * fit)
            * zone_mult
            * (1.0 - fatigue_pen - press_pen);
        let cap = if origin == ShotOrigin::Penalty {
            0.93
        } else {
            0.85
        };
        let p_goal = (xg * mult).clamp(0.01, cap);
        let before = s.events.len();
        let goal = s.record_shot(side, me, assist, xg, p_goal, origin, true);
        // The displayed outcome must always match the recorded event/stats.
        let last = s.events[before..]
            .iter()
            .rev()
            .find(|e| e.player == Some(me))
            .cloned();
        let out = if goal {
            OutcomeKind::Goal
        } else {
            match last.map(|e| (e.kind, e.secondary.is_some())) {
                Some((MatchEventKind::ShotSaved, _))
                | Some((MatchEventKind::PenaltyMissed, true)) => OutcomeKind::Saved,
                Some((MatchEventKind::ShotBlocked, _)) => OutcomeKind::Blocked,
                _ => OutcomeKind::Wide,
            }
        };
        (out, xg)
    };

    match action {
        Shoot | FirstTimeShot | ControlAndShoot => {
            let base = match (p.view.situation, action) {
                (SituationKind::InBoxChance, FirstTimeShot) => 0.26,
                (SituationKind::InBoxChance, _) => 0.3,
                (SituationKind::Counterattack, _) => 0.14,
                (SituationKind::CrossIncoming, _) => 0.09,
                _ => 0.065,
            };
            let base = if p.view.tags.contains(&ContextTag::KeeperOffLine) {
                base * 1.5
            } else {
                base
            };
            let zone_mult = match (m.placement, zone) {
                (Some(pl), _) => 0.8 + 0.4 * pl,
                (None, Some(0) | Some(2) | Some(3) | Some(5)) => 1.15,
                (None, Some(_)) => 0.8,
                (None, None) => 1.0,
            };
            let (o, x) = shot(s, base, ShotOrigin::OpenPlay, zone_mult);
            outcome = o;
            xg_rec = x;
        }
        Header => {
            let zone_mult = m.placement.map_or(1.0, |pl| 0.8 + 0.4 * pl);
            let (o, x) = shot(s, 0.13, ShotOrigin::Header, zone_mult);
            outcome = o;
            xg_rec = x;
        }
        PenaltyKick => {
            let z = zone.unwrap_or(4);
            // A keeper who read the aim dives on it.
            let keeper_zone = if m.keeper_read { z } else { p.keeper_zone };
            let zone_mult = if z == keeper_zone {
                0.25
            } else if z % 3 == keeper_zone % 3 {
                0.7
            } else if z < 3 {
                1.08
            } else {
                1.0
            };
            let (o, x) = shot(s, 0.76, ShotOrigin::Penalty, zone_mult);
            outcome = o;
            xg_rec = x;
        }
        ThroughBall | SquarePass => {
            let p_ok = (0.18 + 0.75 * idx).clamp(0.05, 0.95);
            s.line(me).passes += 1;
            s.sides[side.idx()].stats.passes += 1;
            if s.rng.chance(p_ok) {
                s.line(me).passes_completed += 1;
                s.sides[side.idx()].stats.passes_completed += 1;
                let mate = p
                    .view
                    .teammate
                    .filter(|t| s.sides[side.idx()].on_pitch.iter().any(|o| o.id == *t));
                if let Some(mate) = mate {
                    let base_xg = if action == SquarePass { 0.34 } else { 0.24 } * (0.7 + 0.6 * q);
                    let mp = &players[&mate];
                    let fin = mp
                        .attributes
                        .weighted(&[(Attr::Finishing, 1.0), (Attr::Composure, 0.5)]);
                    let p_goal = (base_xg * (1.0 + (fin - 0.4)) * (1.2 - p.keeper_strength * 0.5))
                        .clamp(0.02, 0.8);
                    let goal = s.record_shot(
                        side,
                        mate,
                        Some(me),
                        base_xg,
                        p_goal,
                        ShotOrigin::OpenPlay,
                        false,
                    );
                    xg_rec = base_xg;
                    outcome = OutcomeKind::AssistChance;
                    if goal {
                        assisted = Some(mate);
                    }
                } else {
                    outcome = OutcomeKind::KeptPossession;
                }
            } else {
                outcome = OutcomeKind::LostBall;
                let opp = side.other();
                s.sides[opp.idx()].stats.interceptions += 1;
                if let Some(o) = p.view.opponent {
                    s.line(o).interceptions += 1;
                }
            }
        }
        Dribble => {
            let p_ok = (0.12 + 0.8 * idx).clamp(0.05, 0.92);
            s.line(me).dribbles += 1;
            let opp = side.other();
            s.sides[side.idx()].stats.duels += 1;
            s.sides[opp.idx()].stats.duels += 1;
            s.line(me).duels += 1;
            if s.rng.chance(p_ok) {
                s.line(me).dribbles_won += 1;
                s.line(me).duels_won += 1;
                s.sides[side.idx()].stats.duels_won += 1;
                s.push_event(
                    minute,
                    side,
                    MatchEventKind::Dribble,
                    Some(me),
                    p.view.opponent,
                    None,
                    true,
                );
                let r = s.rng.f32();
                if r < 0.14 {
                    // Brought down.
                    if let Some(o) = p.view.opponent {
                        s.sides[opp.idx()].stats.fouls += 1;
                        s.line(o).fouls += 1;
                        s.push_event(
                            minute,
                            opp,
                            MatchEventKind::Foul,
                            Some(o),
                            Some(me),
                            None,
                            true,
                        );
                    }
                    if p.view.situation == SituationKind::InBoxChance || s.rng.chance(0.25) {
                        outcome = OutcomeKind::PenaltyWon;
                        s.push_event(
                            minute,
                            side,
                            MatchEventKind::PenaltyAwarded,
                            Some(me),
                            None,
                            None,
                            true,
                        );
                        let taker = s.penalty_taker(side, players);
                        if taker == me || me_p.state.coach_confidence > 55.0 {
                            chain = Some(SituationKind::Penalty);
                        } else {
                            s.npc_shot_from(side, players, bal, taker, None, ShotOrigin::Penalty);
                        }
                    } else {
                        outcome = OutcomeKind::FoulWon;
                        s.push_event(
                            minute,
                            side,
                            MatchEventKind::FreeKick,
                            Some(me),
                            None,
                            None,
                            true,
                        );
                    }
                } else {
                    outcome = OutcomeKind::KeptPossession;
                    // Beating the defender opens the box.
                    chain = Some(SituationKind::InBoxChance);
                }
            } else {
                outcome = OutcomeKind::LostBall;
                s.sides[opp.idx()].stats.duels_won += 1;
                if let Some(o) = p.view.opponent {
                    let l = s.line(o);
                    l.tackles += 1;
                    l.duels += 1;
                    l.duels_won += 1;
                }
            }
        }
        KeepBall | HoldShape => {
            let p_ok = (0.5 + 0.45 * idx).clamp(0.2, 0.97);
            if action == KeepBall {
                s.line(me).passes += 1;
                s.sides[side.idx()].stats.passes += 1;
            }
            if s.rng.chance(p_ok) {
                if action == KeepBall {
                    s.line(me).passes_completed += 1;
                    s.sides[side.idx()].stats.passes_completed += 1;
                }
                outcome = if action == KeepBall {
                    OutcomeKind::KeptPossession
                } else {
                    OutcomeKind::NoEffect
                };
            } else {
                outcome = OutcomeKind::LostBall;
            }
        }
        HoldPosition => {
            // The ball goes to a teammate at the far post.
            outcome = OutcomeKind::NoEffect;
            if let Some(mate) = p.view.teammate {
                if s.rng.chance(0.5) {
                    s.npc_shot_from(side, players, bal, mate, None, ShotOrigin::Header);
                }
            }
        }
        Press => {
            let p_ok = (0.1 + 0.7 * idx).clamp(0.05, 0.85);
            let opp = side.other();
            s.line(me).duels += 1;
            s.sides[side.idx()].stats.duels += 1;
            s.sides[opp.idx()].stats.duels += 1;
            if s.rng.chance(p_ok) {
                outcome = OutcomeKind::BallWon;
                s.line(me).duels_won += 1;
                s.line(me).interceptions += 1;
                s.sides[side.idx()].stats.duels_won += 1;
                s.sides[side.idx()].stats.interceptions += 1;
                s.push_event(
                    minute,
                    side,
                    MatchEventKind::Interception,
                    Some(me),
                    p.view.opponent,
                    None,
                    true,
                );
                if s.rng.chance(0.45) {
                    chain = Some(SituationKind::Counterattack);
                }
            } else {
                s.sides[opp.idx()].stats.duels_won += 1;
                outcome = OutcomeKind::NoEffect;
            }
            // Pressing costs energy.
            let me_id = me;
            if let Some(o) = s.sides[side.idx()]
                .on_pitch
                .iter_mut()
                .find(|o| o.id == me_id)
            {
                o.fatigue = (o.fatigue + 3.0).min(100.0);
            }
        }
        _ => unreachable!("defensive actions are resolved by crate::defending"),
    }
    finish_resolution(
        s, &p, action, q, fit, outcome, xg_rec, assisted, chain, players,
    );
}

#[allow(clippy::too_many_arguments)]
fn finish_resolution(
    s: &mut MatchSession,
    p: &PendingIntervention,
    action: ActionKind,
    q: f32,
    fit: f32,
    outcome: OutcomeKind,
    xg: f32,
    assisted: Option<PlayerId>,
    chain: Option<SituationKind>,
    players: &Players,
) {
    let result = InterventionResult {
        intervention: p.view.id,
        minute: p.view.minute,
        situation: p.view.situation,
        action,
        execution: grade(q),
        quality: q,
        fitness: fit,
        outcome,
        xg,
        assisted,
    };
    s.results.push(result.clone());
    s.last_result = Some(result);
    if let Some(next) = chain {
        let forced = matches!(next, SituationKind::Penalty | SituationKind::PenaltyAgainst);
        if s.can_intervene() || forced {
            let bal = &GameData::embedded().balancing;
            s.open_intervention(next, p.side, players, None, bal);
        }
    }
}

/// Actions resolved by `crate::defending`.
pub fn is_defensive_action(action: ActionKind) -> bool {
    use ActionKind::*;
    matches!(
        action,
        SlidingTackle
            | StandingTackle
            | Jockey
            | Intercept
            | TrackRunner
            | ClearHeader
            | BoxOut
            | BlockShot
            | CloseDown
            | Dive
            | StayCentral
            | RushOut
            | Claim
            | Punch
            | QuickThrow
            | LongKick
            | SlowDown
    )
}

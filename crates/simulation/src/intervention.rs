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
use fl_domain::player::{Foot, Player, Position};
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
    /// Chance quality already drawn for a natural shot before it opened a QTE.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub natural_shot_xg: Option<f32>,
    /// Reading of the defensive gesture once submitted (FOO-8).
    #[serde(default)]
    pub defence: Option<crate::defensive_qte::DefenceReading>,
}

pub fn qte_for(action: ActionKind) -> Option<QteKind> {
    use ActionKind::*;
    match action {
        Shoot | ControlAndShoot => Some(QteKind::Strike),
        FirstTimeShot | Header => Some(QteKind::Contact),
        PenaltyKick => Some(QteKind::Penalty),
        Press => Some(QteKind::Timing),
        Dribble => Some(QteKind::Dribble),
        ThroughBall => Some(QteKind::Pass),
        KeepBall => Some(QteKind::Control),
        SquarePass | HoldPosition | HoldShape => None,
        BlockShot | Claim | Punch => Some(QteKind::Timing),
        // Defensive and goalkeeper gestures (see `crate::defensive_qte`).
        SlidingTackle | StandingTackle => Some(QteKind::Tackle),
        Intercept => Some(QteKind::Intercept),
        ClearHeader => Some(QteKind::Aerial),
        Dive => Some(QteKind::Save),
        RushOut => Some(QteKind::RushOut),
        QuickThrow | LongKick => Some(QteKind::Distribution),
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
        natural_shot_xg: None,
        defence: None,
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

fn make_qte(s: &mut MatchSession, kind: QteKind, skill: f32, pressure: f32) -> QteSpec {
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
    let window = window.max(30);
    QteSpec {
        kind,
        difficulty,
        window_ms: match kind {
            // Reaction window after the defender commits (human reaction ≈ 250 ms).
            QteKind::Dribble => window * 7 / 2,
            QteKind::Control => window * 3 / 2,
            _ => window,
        },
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
            // Dribble, control and defensive gestures: refined once the cue is known.
            QteKind::Dribble | QteKind::Control => 2500,
            QteKind::Pass => (3600.0 * factor.min(1.5)) as u32,
            _ => 2500,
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
        defence: None,
        cue: None,
    }
}

/// Adapts a generic QTE to the gesture: a placed shot asks for less power
/// and a steadier aim than a strike from distance; a penalty taker only
/// fights his nerves. Consumes no randomness.
fn contextualise(spec: &mut QteSpec, action: ActionKind) {
    // `target_power` is drawn in 0.5..0.82 by `build_qte`.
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

/// Side whose escape forces the weaker foot (attacking to the right, "up"
/// is the player's left). Two-footed players have none.
fn weak_side(foot: Foot) -> i8 {
    match foot {
        Foot::Right => -1,
        Foot::Left => 1,
        Foot::Both => 0,
    }
}

fn rand_side(s: &mut MatchSession) -> i8 {
    if s.rng.chance(0.5) {
        -1
    } else {
        1
    }
}

/// The complete QTE of an action: base spec, then the cue and the time limit
/// it sets. The only way the engine builds a spec, so a gesture kind always
/// leaves with its cue (checked by `choose` through `spec_is_complete`).
pub fn build_qte(
    s: &mut MatchSession,
    kind: QteKind,
    skill: f32,
    pressure: f32,
    situation: SituationKind,
    tags: &[ContextTag],
    foot: Foot,
) -> QteSpec {
    let mut spec = make_qte(s, kind, skill, pressure);
    gesture_cue(s, &mut spec, situation, tags, foot, pressure);
    spec
}

/// A field-player gesture kind carries a `GestureCue` of its own family, a
/// defensive or goalkeeper gesture kind carries a `DefenceCue` (and no
/// `GestureCue`), every other kind carries neither.
pub fn spec_is_complete(spec: &QteSpec) -> bool {
    (spec.defence.is_none()
        && matches!(
            (spec.kind, &spec.cue),
            (QteKind::Dribble, Some(GestureCue::Dribble { .. }))
                | (QteKind::Pass, Some(GestureCue::Pass { .. }))
                | (QteKind::Control, Some(GestureCue::Control { .. }))
                | (
                    QteKind::Timing
                        | QteKind::Sequence
                        | QteKind::Direction
                        | QteKind::Power
                        | QteKind::Strike
                        | QteKind::Contact
                        | QteKind::Penalty,
                    None
                )
        ))
        || (crate::defensive_qte::is_defence_kind(spec.kind)
            && spec.cue.is_none()
            && spec.defence.is_some())
}

/// What a dribble, pass or control QTE asks the player to read. Varies with
/// pressure, the player's foot and the zone of the pitch. Also sets the
/// QTE time limit, which depends on the cue.
pub fn gesture_cue(
    s: &mut MatchSession,
    spec: &mut QteSpec,
    situation: SituationKind,
    tags: &[ContextTag],
    foot: Foot,
    pressure: f32,
) {
    let has = |t: ContextTag| tags.contains(&t);
    let in_box = situation == SituationKind::InBoxChance;
    spec.cue = match spec.kind {
        QteKind::Dribble => {
            let defender_side = rand_side(s);
            // In the box defenders wait longer (a foul is a penalty); a
            // closing defender commits early.
            let mut commit = s.rng.range_f32(650.0, 1300.0);
            if in_box {
                commit += 250.0;
            }
            if has(ContextTag::DefenderClosing) {
                commit -= 200.0;
            }
            let commit_ms = commit.max(400.0) as u32;
            spec.duration_ms = commit_ms + 1300;
            Some(GestureCue::Dribble {
                defender_side,
                commit_ms,
                weak_side: weak_side(foot),
            })
        }
        QteKind::Pass => {
            let mate_from = s.rng.range_f32(0.05, 0.3);
            let mut mate_speed = s.rng.range_f32(0.16, 0.26);
            if has(ContextTag::TeammateRunning) || has(ContextTag::HighDefensiveLine) {
                mate_speed += 0.06;
            }
            let interceptor = s.rng.range_f32(0.35, 0.75);
            let mut reach = 0.08 + 0.06 * pressure.min(1.0);
            if situation == SituationKind::Counterattack || has(ContextTag::OpenSpace) {
                reach -= 0.02;
            }
            if in_box || has(ContextTag::CrowdedBox) {
                reach += 0.03;
            }
            Some(GestureCue::Pass {
                mate_from,
                mate_speed,
                interceptor,
                interceptor_reach: reach,
                weak_foot: has(ContextTag::WeakFoot),
                tolerance: pass_tolerance(spec.window_ms, has(ContextTag::WeakFoot)),
                through_power: PASS_THROUGH_POWER,
                charge_ms: PASS_CHARGE_MS,
                flight_fast_ms: pass_travel_ms(1.0) as u32,
                flight_slow_ms: pass_travel_ms(0.0) as u32,
            })
        }
        QteKind::Control => {
            let ball_height = s.rng.range_f32(0.0, 1.0);
            let mut ball_pace = s.rng.range_f32(0.2, 0.85);
            if situation == SituationKind::Counterattack {
                ball_pace = (ball_pace + 0.1).min(1.0);
            }
            let arrival_ms = s.rng.range_f32(900.0, 1500.0) as u32;
            let side = rand_side(s);
            let pressure_side = if has(ContextTag::DefenderClosing) || s.rng.chance(0.5) {
                side
            } else {
                0
            };
            spec.duration_ms = arrival_ms + 1200;
            Some(GestureCue::Control {
                ball_height,
                ball_pace,
                arrival_ms,
                pressure_side,
                weak_foot: has(ContextTag::WeakFoot),
                cushion_full_ms: CUSHION_FULL_MS,
            })
        }
        _ => None,
    };
}

/// Engine reading of a raw QTE measurement.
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
    /// The gesture cannot succeed whatever the dice say: dribbling into the
    /// defender, or a pass played into the interceptor's reach.
    pub forced_failure: bool,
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
            forced_failure: false,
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
/// of a penalty. Every other QTE kind is read by `measure`.
pub fn measure_shot(
    spec: &QteSpec,
    action: ActionKind,
    input: &QteInput,
    keeper_strength: f32,
) -> Result<Measured, String> {
    let q = quality(spec, input)?;
    let finish = |x: f32, y: f32, q: f32, keeper_read: bool| {
        let on_target = in_frame(x, y);
        Measured {
            forced_failure: false,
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
        _ => measure(spec, input)?,
    })
}

/// Reached quality for an error measured against a tolerance (shared curve).
fn tolerance_curve(err: f32, tol: f32, slope: f32) -> f32 {
    let tol = tol.max(1e-3);
    if err <= tol {
        1.0 - 0.15 * err / tol
    } else {
        (0.85 - (err - tol) * slope).max(0.0)
    }
}

/// Teammate position on his run (0..1) `t_ms` after the start of the QTE: a
/// constant speed, stopping at the end of the run (1). The UI draws him with
/// the same law; `tests/field_qte.rs` pins it to a fixture the UI tests read.
pub fn mate_position(mate_from: f32, mate_speed: f32, t_ms: f32) -> f32 {
    (mate_from + mate_speed * t_ms / 1000.0).min(1.0)
}

/// Ball travel time (ms) of a pass played with `power` 0..1: linear between
/// the slow and the fast flight carried by the cue.
pub fn pass_travel_ms(power: f32) -> f32 {
    1100.0 - 700.0 * power.clamp(0.0, 1.0)
}

/// Ideal cushion for an incoming ball: the harder and higher it comes, the
/// more the touch must give.
pub fn ideal_cushion(ball_height: f32, ball_pace: f32) -> f32 {
    (0.2 + 0.45 * ball_pace + 0.3 * ball_height).clamp(0.1, 0.95)
}

/// Pace above which a pass goes through the interceptor's reach.
pub const PASS_THROUGH_POWER: f32 = 0.7;

/// The pass pace gauge rises from 0 to full in this many ms (staged by the UI).
pub const PASS_CHARGE_MS: u32 = 1400;

/// A touch held this long (ms) gives a full cushion (staged by the UI).
pub const CUSHION_FULL_MS: u32 = 700;

/// Largest reaction/error (ms) the engine takes into account for a dribble or
/// control measurement. Far above any real gesture; beyond it the quality is
/// at its floor anyway, so a larger value (untimed mode has no deadline) is
/// clamped to it rather than refused, which would leave the intervention stuck.
pub const MAX_GESTURE_MS: u32 = 600_000;
const MAX_GESTURE_I32: i32 = MAX_GESTURE_MS as i32;

/// Effective pass dosage tolerance (half-width of the green zone, 0..1).
pub fn pass_tolerance(window_ms: u32, weak_foot: bool) -> f32 {
    window_ms.max(1) as f32 / 1000.0 * if weak_foot { 0.8 } else { 1.0 }
}

/// Convert a raw UI measurement into an execution quality and the
/// consequences only the gesture can decide.
pub fn measure(spec: &QteSpec, input: &QteInput) -> Result<Measured, String> {
    let w = spec.window_ms.max(1) as f32;
    let cue_missing = || "QTE cue missing".to_string();
    let (q, forced_failure) = match (spec.kind, input) {
        (QteKind::Dribble, QteInput::Dribble { side, reaction_ms }) => {
            let Some(GestureCue::Dribble {
                defender_side,
                weak_side,
                ..
            }) = spec.cue
            else {
                return Err(cue_missing());
            };
            if !(-1..=1).contains(side) {
                return Err("invalid dribble side".into());
            }
            // Untimed mode has no deadline: a slow reading is legitimate and
            // already at the quality floor, so bring it into range, never refuse.
            let reaction_ms = &(*reaction_ms).clamp(-MAX_GESTURE_I32, MAX_GESTURE_I32);
            if *side == 0 || *side == defender_side {
                // No move, or straight into the defender: he takes the ball.
                (0.05, true)
            } else {
                let mut q = if *reaction_ms < 0 {
                    // Guessed before he committed: he reads it and recovers.
                    (0.55 - reaction_ms.unsigned_abs() as f32 / (4.0 * w)).max(0.2)
                } else {
                    let r = *reaction_ms as f32;
                    if r <= w {
                        1.0 - 0.15 * r / w
                    } else {
                        (0.85 - (r - w) / (2.5 * w)).max(0.1)
                    }
                };
                if *side == weak_side {
                    q *= 0.88;
                }
                (q, false)
            }
        }
        (
            QteKind::Pass,
            QteInput::Pass {
                aim,
                power,
                release_ms,
            },
        ) => {
            let Some(GestureCue::Pass {
                mate_from,
                mate_speed,
                interceptor,
                interceptor_reach,
                tolerance,
                through_power,
                ..
            }) = spec.cue
            else {
                return Err(cue_missing());
            };
            if !aim.is_finite() || !power.is_finite() {
                return Err("non-finite QTE measurement".into());
            }
            let aim = aim.clamp(0.0, 1.0);
            let power = power.clamp(0.0, 1.0);
            let tol = tolerance.max(1e-3);
            let mate_at = mate_position(
                mate_from,
                mate_speed,
                *release_ms as f32 + pass_travel_ms(power),
            );
            let q_aim = tolerance_curve((aim - mate_at).abs(), tol * 0.8, 3.0);
            let dose = power - spec.target_power;
            let mut q_pow = tolerance_curve(dose.abs(), tol, 3.0);
            if dose > tol {
                // Over-hit: the ball runs on towards the keeper.
                q_pow *= 0.85;
            }
            let intercepted =
                (aim - interceptor).abs() < interceptor_reach && power < through_power;
            (0.6 * q_aim + 0.4 * q_pow, intercepted)
        }
        (
            QteKind::Control,
            QteInput::Control {
                error_ms,
                cushion,
                turn,
            },
        ) => {
            let Some(GestureCue::Control {
                ball_height,
                ball_pace,
                pressure_side,
                weak_foot,
                ..
            }) = spec.cue
            else {
                return Err(cue_missing());
            };
            if !cushion.is_finite() {
                return Err("non-finite QTE measurement".into());
            }
            if !(-1..=1).contains(turn) {
                return Err("invalid control orientation".into());
            }
            let error_ms = (*error_ms).clamp(-MAX_GESTURE_I32, MAX_GESTURE_I32);
            let foot = if weak_foot { 0.8 } else { 1.0 };
            let wt = w * foot;
            let e = error_ms.unsigned_abs() as f32;
            let q_t = if e <= wt {
                1.0 - 0.15 * e / wt
            } else {
                (0.85 - (e - wt) / (2.5 * wt)).max(0.0)
            };
            let tol = (w / 1000.0 * 1.5).clamp(0.08, 0.3) * foot;
            let ideal = ideal_cushion(ball_height, ball_pace);
            let q_c = tolerance_curve((cushion.clamp(0.0, 1.0) - ideal).abs(), tol, 2.5);
            let orient = if pressure_side == 0 {
                1.0
            } else if *turn == pressure_side {
                0.55 // turned straight into the presser
            } else if *turn == 0 {
                0.85 // shielding: safe but slower
            } else {
                1.0
            };
            ((0.55 * q_t + 0.45 * q_c) * orient, false)
        }
        (QteKind::Dribble | QteKind::Pass | QteKind::Control, QteInput::Auto) => {
            return Err("auto handled by engine".into())
        }
        (QteKind::Dribble | QteKind::Pass | QteKind::Control, _) => {
            return Err("QTE input does not match the QTE kind".into())
        }
        _ => (quality(spec, input)?, false),
    };
    Ok(Measured {
        forced_failure,
        ..Measured::plain(q.clamp(0.0, 1.0), None)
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
    if let Some(r) = crate::defensive_qte::reading(spec, input)? {
        return Ok(r.quality);
    }
    if matches!(
        spec.kind,
        QteKind::Dribble | QteKind::Pass | QteKind::Control
    ) {
        return measure(spec, input).map(|m| m.quality);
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
    let situation = pending.view.situation;
    let tags = pending.view.tags.clone();
    match qte_for(action) {
        Some(kind) => {
            let mut spec = build_qte(s, kind, skill, pr, situation, &tags, players[&me].foot);
            contextualise(&mut spec, action);
            crate::defensive_qte::stage(s, &mut spec, action, situation, &tags);
            if !spec_is_complete(&spec) {
                return Err("QTE kind and cue disagree".into());
            }
            let p = s.pending.as_mut().expect("checked");
            p.view.chosen = Some(action);
            p.view.qte = Some(spec);
            Ok(true)
        }
        None => {
            let q = auto_quality(s, skill);
            resolve(s, action, Measured::plain(q, None), false, players);
            Ok(false)
        }
    }
}

pub fn submit(s: &mut MatchSession, input: &QteInput, players: &Players) -> Result<(), String> {
    let pending = s.pending.as_ref().ok_or("no pending intervention")?;
    let action = pending.view.chosen.ok_or("choose an action first")?;
    let spec = pending.view.qte.clone().ok_or("no QTE pending")?;
    let me = s.protagonist.expect("pending implies protagonist");
    // One reading of the measurement gives both the quality and the verdict.
    let defence = crate::defensive_qte::reading(&spec, input)?;
    let mut m = match (input, defence) {
        (QteInput::Auto, _) => {
            let skill = action_skill(&players[&me], action, pending.view.situation);
            Measured::plain(auto_quality(s, skill), None)
        }
        (_, Some(r)) => Measured::plain(r.quality, None),
        (other, None) => measure_shot(&spec, action, other, pending.keeper_strength)?,
    };
    let zone = match input {
        QteInput::Direction { zone, .. } => Some(*zone),
        // "Let my player execute" a save: he dives like the automatic keeper,
        // against the shot that was shown (resolved in `defending`).
        QteInput::Auto if action == ActionKind::Dive => Some(s.rng.range_u32(0, 5) as u8),
        _ => m.zone,
    };
    m.zone = zone;
    s.pending.as_mut().expect("checked").defence = defence;
    resolve(s, action, m, !matches!(input, QteInput::Auto), players);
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
    // After a declined opportunity, the character goes for an action with a
    // QTE when there is one (see `crate::cadence`).
    let only_qte = s.qte_overdue() && p.fitness.iter().any(|(a, _)| qte_for(*a).is_some());
    let action = p.view.chosen.unwrap_or_else(|| {
        p.fitness
            .iter()
            .filter(|(a, _)| !only_qte || qte_for(*a).is_some())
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
    resolve(s, action, Measured::plain(q, zone), false, players);
}

fn resolve(
    s: &mut MatchSession,
    action: ActionKind,
    m: Measured,
    // The outcome comes from a gesture (not from automatic simulation).
    measured: bool,
    players: &Players,
) {
    use ActionKind::*;
    let (q, zone, forced_failure) = (m.quality, m.zone, m.forced_failure);
    let p = s.pending.take().expect("resolve requires pending");
    s.note_intervention_outcome(qte_for(action).is_some());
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
            let base = p.natural_shot_xg.unwrap_or_else(|| {
                if p.view.tags.contains(&ContextTag::KeeperOffLine) {
                    base * 1.5
                } else {
                    base
                }
            });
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
            let (o, x) = shot(
                s,
                p.natural_shot_xg.unwrap_or(0.13),
                ShotOrigin::Header,
                zone_mult,
            );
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
            let p_ok = if forced_failure {
                0.0 // played into the interceptor's reach
            } else {
                (0.18 + 0.75 * idx).clamp(0.05, 0.95)
            };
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
                // Only a played gesture stages the interception as an event:
                // automatic simulation keeps its stream of events (and the
                // save size) exactly as before.
                if measured {
                    s.push_event(
                        minute,
                        opp,
                        MatchEventKind::Interception,
                        p.view.opponent,
                        Some(me),
                        None,
                        false,
                    );
                }
            }
        }
        Dribble => {
            let p_ok = if forced_failure {
                0.0 // no move, or straight into the defender
            } else {
                (0.12 + 0.8 * idx).clamp(0.05, 0.92)
            };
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
                        let mut taker = s.penalty_taker(side, players);
                        if (taker == me || me_p.state.coach_confidence > 55.0)
                            && s.can_chain_intervention()
                        {
                            chain = Some(SituationKind::Penalty);
                        } else {
                            if taker == me {
                                // No QTE credit: a teammate takes it.
                                taker = s.penalty_taker_excluding(side, players, Some(me));
                            }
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
        finish: p
            .view
            .qte
            .as_ref()
            .and_then(|spec| spec.defence.as_ref())
            .map(|cue| crate::defensive_qte::finish(cue, p.defence.as_ref())),
    };
    s.results.push(result.clone());
    s.last_result = Some(result);
    if let Some(next) = chain {
        // Follow-ups use the credit of the next QTE windows (see `crate::cadence`).
        if s.can_chain_intervention() {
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

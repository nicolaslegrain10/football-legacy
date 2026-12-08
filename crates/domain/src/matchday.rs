//! Match data: events, statistics, interventions and QTE contracts.

use crate::ids::{ClubId, FixtureId, PlayerId};
use crate::player::Position;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Side {
    Home,
    Away,
}

impl SituationKind {
    /// Situations where the character defends (outfield or goalkeeper).
    pub fn is_defensive(self) -> bool {
        matches!(
            self,
            SituationKind::AttackerDribbling
                | SituationKind::ThroughBallDefence
                | SituationKind::AerialDuel
                | SituationKind::ShotToBlock
                | SituationKind::KeeperShot
                | SituationKind::KeeperOneOnOne
                | SituationKind::KeeperCross
                | SituationKind::PenaltyAgainst
                | SituationKind::KeeperDistribution
        )
    }
}

impl Side {
    pub fn other(self) -> Side {
        match self {
            Side::Home => Side::Away,
            Side::Away => Side::Home,
        }
    }
    pub fn idx(self) -> usize {
        match self {
            Side::Home => 0,
            Side::Away => 1,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum MatchEventKind {
    KickOff,
    HalfTime,
    FullTime,
    Goal,
    PenaltyGoal,
    ShotSaved,
    ShotBlocked,
    ShotWide,
    Corner,
    Foul,
    FreeKick,
    PenaltyAwarded,
    PenaltyMissed,
    YellowCard,
    RedCard,
    Offside,
    Substitution,
    BigChance,
    Interception,
    Dribble,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct MatchEvent {
    pub minute: u8,
    pub side: Side,
    pub kind: MatchEventKind,
    pub player: Option<PlayerId>,
    /// Assist provider, substituted player, fouled player… depending on kind.
    pub secondary: Option<PlayerId>,
    pub xg: Option<f32>,
    /// True when the event results from an intervention of the main character.
    pub by_protagonist: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS, Default)]
#[ts(export)]
pub struct TeamStats {
    pub possessions: u32,
    pub passes: u32,
    pub passes_completed: u32,
    pub shots: u32,
    pub shots_on_target: u32,
    pub xg: f32,
    pub corners: u32,
    pub fouls: u32,
    pub yellow_cards: u32,
    pub red_cards: u32,
    pub offsides: u32,
    pub saves: u32,
    pub duels: u32,
    pub duels_won: u32,
    pub interceptions: u32,
    pub chances_created: u32,
}

impl TeamStats {
    pub fn pass_accuracy(&self) -> f32 {
        if self.passes == 0 {
            0.0
        } else {
            self.passes_completed as f32 / self.passes as f32
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS, Default)]
#[ts(export)]
pub struct PlayerLine {
    pub player: PlayerId,
    pub side: Option<Side>,
    pub position: Option<Position>,
    pub started: bool,
    pub minutes: u8,
    pub goals: u8,
    pub assists: u8,
    pub shots: u8,
    pub shots_on_target: u8,
    pub xg: f32,
    pub xa: f32,
    pub key_passes: u8,
    pub passes: u16,
    pub passes_completed: u16,
    pub duels: u8,
    pub duels_won: u8,
    pub dribbles: u8,
    pub dribbles_won: u8,
    pub tackles: u8,
    pub interceptions: u8,
    pub saves: u8,
    pub fouls: u8,
    pub yellow_cards: u8,
    pub red_cards: u8,
    pub rating: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct MatchReport {
    pub fixture: FixtureId,
    pub week: u8,
    pub home: ClubId,
    pub away: ClubId,
    pub home_goals: u8,
    pub away_goals: u8,
    pub events: Vec<MatchEvent>,
    pub home_stats: TeamStats,
    pub away_stats: TeamStats,
    pub lines: Vec<PlayerLine>,
    pub man_of_the_match: Option<PlayerId>,
    pub interventions: Vec<InterventionResult>,
}

// ---------------------------------------------------------------------------
// Interventions & QTE
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum SituationKind {
    /// Ball received ~25 m from goal, defence set.
    EdgeOfBox,
    /// Inside the box, chance on, defender closing.
    InBoxChance,
    /// Transition with space ahead.
    Counterattack,
    /// A cross is coming in.
    CrossIncoming,
    /// Penalty kick, character designated taker.
    Penalty,
    /// Opponent building from the back near the character.
    PressingTrigger,
    /// Opponent running at the character (outfield defender).
    AttackerDribbling,
    /// A through ball is played behind the defence.
    ThroughBallDefence,
    /// A cross into the character's box.
    AerialDuel,
    /// An opponent is about to shoot near the character.
    ShotToBlock,
    /// Goalkeeper: shot on goal.
    KeeperShot,
    /// Goalkeeper: attacker through on goal.
    KeeperOneOnOne,
    /// Goalkeeper: high cross into the box.
    KeeperCross,
    /// Goalkeeper: penalty against.
    PenaltyAgainst,
    /// Goalkeeper: ball in hands after a save.
    KeeperDistribution,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum ActionKind {
    Shoot,
    FirstTimeShot,
    ControlAndShoot,
    ThroughBall,
    Dribble,
    KeepBall,
    SquarePass,
    Header,
    HoldPosition,
    Press,
    HoldShape,
    PenaltyKick,
    SlidingTackle,
    StandingTackle,
    Jockey,
    Intercept,
    TrackRunner,
    ClearHeader,
    BoxOut,
    BlockShot,
    CloseDown,
    Dive,
    StayCentral,
    RushOut,
    Claim,
    Punch,
    QuickThrow,
    LongKick,
    SlowDown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum QteKind {
    /// Release on a moving marker inside a target window.
    Timing,
    /// Aim at a zone with a drifting reticle.
    Direction,
    /// Reproduce a short key sequence.
    Sequence,
    /// Hold and release to dose power.
    Power,
    /// Read the defender's commitment and escape on the other side.
    Dribble,
    /// Lead a running teammate past an interceptor, dosing the pace.
    Pass,
    /// Cushion an incoming ball and orient the first touch away from pressure.
    Control,
}

/// What a field-player gesture QTE asks the player to read. Generated by the
/// engine (deterministic); the frontend only stages it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[ts(export)]
pub enum GestureCue {
    Dribble {
        /// Side the defender commits to: -1 = up/left, 1 = down/right.
        defender_side: i8,
        /// When (ms after the start) the defender commits and shows his side.
        commit_ms: u32,
        /// Side that forces the weaker foot (-1, 1, or 0 when two-footed).
        weak_side: i8,
    },
    Pass {
        /// Teammate position on his run (0..1) when the QTE starts.
        mate_from: f32,
        /// Teammate speed, in run fraction per second. He runs at constant speed
        /// and stops at 1 (`mate_position`); the UI uses the same law, pinned
        /// by the fixture `packages/qte/src/fixtures/engine-kinematics.json`.
        mate_speed: f32,
        /// Interceptor position on the run (0..1) and reach (half-width).
        interceptor: f32,
        interceptor_reach: f32,
        /// The pass has to be played on the weaker foot.
        weak_foot: bool,
        /// Effective dosage tolerance (±, in power 0..1): the half-width of
        /// the green zone. Already narrowed on the weaker foot.
        tolerance: f32,
        /// Pace at or above which the ball goes through the interceptor's reach.
        through_power: f32,
        /// Time (ms) the pace gauge takes to rise from 0 to full.
        charge_ms: u32,
        /// Ball travel time (ms) for a full-pace and a zero-pace pass. The
        /// flight is linear in between (`pass_travel_ms`, same fixture).
        flight_fast_ms: u32,
        flight_slow_ms: u32,
    },
    Control {
        /// Incoming ball: height 0 (along the ground) .. 1 (dropping from high).
        ball_height: f32,
        /// Incoming ball pace 0..1.
        ball_pace: f32,
        /// When (ms after the start) the ball reaches the player.
        arrival_ms: u32,
        /// Side the pressing opponent comes from (-1, 1, or 0 when nobody presses).
        pressure_side: i8,
        /// The touch has to be taken on the weaker foot.
        weak_foot: bool,
        /// Time (ms) of held touch that gives a full cushion (1.0).
        cushion_full_ms: u32,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum QteKey {
    Up,
    Down,
    Left,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum ContextTag {
    DefenderClosing,
    TeammateRunning,
    KeeperOffLine,
    TightAngle,
    OpenSpace,
    HighDefensiveLine,
    Tired,
    LateInGame,
    TeamLosing,
    TeamWinning,
    WeakFoot,
    CrowdPressure,
    AttackerFast,
    CoverBehind,
    NoCover,
    CrowdedBox,
    ShooterCloseRange,
}

/// What the frontend needs to stage a QTE. Difficulty and window are
/// computed by the engine from attributes, settings and context.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct QteSpec {
    pub kind: QteKind,
    /// 0 (easy) .. 1 (hard).
    pub difficulty: f32,
    /// Timing: half-width of the perfect window in ms. Power: tolerance in
    /// thousandths of the 0..1 scale. Dribble: reaction window after the
    /// defender commits. Control: touch-timing window (the cushion tolerance
    /// derives from it: `window / 1000 * 1.5`, clamped to 0.08..0.3; both are
    /// narrowed by 0.8 on the weaker foot). Pass: dosage tolerance in
    /// thousandths (the effective, foot-adjusted value is in the cue); the aim
    /// tolerance is 0.8 times that effective value.
    pub window_ms: u32,
    /// Marker period / overall time limit in ms (ignored when untimed).
    pub duration_ms: u32,
    /// Sequence QTE keys.
    pub sequence: Vec<QteKey>,
    /// Power QTE ideal power 0..1.
    pub target_power: f32,
    /// Direction QTE: reticle drift amplitude 0..1.
    pub drift: f32,
    pub untimed: bool,
    /// Dribble, pass and control QTEs: what the player must read.
    #[serde(default)]
    pub cue: Option<GestureCue>,
}

/// Raw measurement produced by the frontend. The engine — not the UI —
/// converts it into an execution quality, so rules are never duplicated.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[ts(export)]
pub enum QteInput {
    Timing {
        /// Signed distance (ms) between release and perfect instant.
        error_ms: i32,
    },
    Direction {
        /// Goal zone aimed 0..5 (top row L,C,R then bottom row L,C,R).
        zone: u8,
        /// Distance of the reticle from the zone centre at release, 0..1.
        offset: f32,
    },
    Sequence {
        correct: u8,
        total: u8,
        elapsed_ms: u32,
    },
    Power {
        power: f32,
    },
    Dribble {
        /// Escape side chosen: -1 = up/left, 1 = down/right, 0 = no move.
        side: i8,
        /// Input time minus the defender's commitment (ms); negative = guessed early.
        reaction_ms: i32,
    },
    Pass {
        /// Point aimed on the teammate's run, 0..1.
        aim: f32,
        /// Pace given to the ball, 0..1.
        power: f32,
        /// When the ball was released (ms after the start).
        release_ms: u32,
    },
    Control {
        /// Touch time minus ball arrival (ms); negative = too early.
        error_ms: i32,
        /// How much the touch was cushioned, 0 (stiff) .. 1 (fully withdrawn).
        cushion: f32,
        /// First-touch orientation: -1 = up/left, 0 = shield, 1 = down/right.
        turn: i8,
    },
    /// Accessibility: let the character's attributes decide.
    Auto,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ChoiceView {
    pub action: ActionKind,
    pub qte: Option<QteKind>,
    /// Estimated tactical relevance 0..1 — only shown on easier difficulties.
    pub hint: Option<f32>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Intervention {
    pub id: u32,
    pub minute: u8,
    pub situation: SituationKind,
    pub tags: Vec<ContextTag>,
    pub teammate: Option<PlayerId>,
    pub opponent: Option<PlayerId>,
    pub choices: Vec<ChoiceView>,
    /// Set once an action requiring a QTE has been chosen.
    pub chosen: Option<ActionKind>,
    pub qte: Option<QteSpec>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum OutcomeKind {
    Goal,
    Saved,
    Blocked,
    Wide,
    AssistChance,
    KeptPossession,
    LostBall,
    CornerWon,
    FoulWon,
    PenaltyWon,
    BallWon,
    NoEffect,
    Cleared,
    FoulConceded,
    ShotConceded,
    GoalConceded,
    KeeperSave,
    PenaltyConceded,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum ExecutionGrade {
    Perfect,
    Good,
    Average,
    Poor,
    Missed,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct InterventionResult {
    pub intervention: u32,
    pub minute: u8,
    pub situation: SituationKind,
    pub action: ActionKind,
    pub execution: ExecutionGrade,
    pub quality: f32,
    pub fitness: f32,
    pub outcome: OutcomeKind,
    pub xg: f32,
    /// Teammate who scored from the character's pass, if any.
    pub assisted: Option<PlayerId>,
}

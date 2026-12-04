use crate::attributes::{Attr, Attributes};
use crate::ids::{ClubId, PlayerId};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Position {
    Gk,
    Cb,
    Fb,
    Dm,
    Cm,
    Am,
    W,
    St,
}

impl Position {
    pub const ALL: [Position; 8] = [
        Position::Gk,
        Position::Cb,
        Position::Fb,
        Position::Dm,
        Position::Cm,
        Position::Am,
        Position::W,
        Position::St,
    ];

    pub fn is_attacker(self) -> bool {
        matches!(self, Position::St | Position::W | Position::Am)
    }
    pub fn is_defender(self) -> bool {
        matches!(self, Position::Cb | Position::Fb)
    }

    /// Attribute weights defining how good a player is at this position.
    pub fn key_attributes(self) -> &'static [(Attr, f32)] {
        use Attr::*;
        match self {
            Position::Gk => &[
                (GkReflexes, 3.0),
                (GkHandling, 2.0),
                (GkPositioning, 2.0),
                (GkOneOnOne, 1.5),
                (GkRushingOut, 1.0),
                (GkReading, 1.5),
                (GkDistribution, 1.0),
                (Concentration, 1.0),
            ],
            Position::Cb => &[
                (Tackling, 2.5),
                (Interceptions, 2.0),
                (Heading, 2.0),
                (Positioning, 2.5),
                (Strength, 1.5),
                (Anticipation, 1.5),
                (Concentration, 1.0),
                (ShortPassing, 0.8),
            ],
            Position::Fb => &[
                (Tackling, 1.8),
                (Speed, 1.5),
                (Stamina, 1.5),
                (Crossing, 1.2),
                (Positioning, 1.5),
                (Interceptions, 1.2),
                (Acceleration, 1.0),
            ],
            Position::Dm => &[
                (Tackling, 2.0),
                (Interceptions, 2.0),
                (ShortPassing, 1.8),
                (Positioning, 2.0),
                (Anticipation, 1.5),
                (Teamwork, 1.0),
                (Stamina, 1.0),
            ],
            Position::Cm => &[
                (ShortPassing, 2.2),
                (Vision, 1.8),
                (BallControl, 1.5),
                (Stamina, 1.5),
                (Teamwork, 1.2),
                (LongPassing, 1.0),
                (Tackling, 0.8),
            ],
            Position::Am => &[
                (Vision, 2.2),
                (ShortPassing, 1.8),
                (Creativity, 1.8),
                (Technique, 1.5),
                (Dribbling, 1.5),
                (BallControl, 1.2),
                (LongShots, 0.8),
            ],
            Position::W => &[
                (Dribbling, 2.2),
                (Speed, 1.8),
                (Acceleration, 1.8),
                (Crossing, 1.5),
                (Technique, 1.2),
                (Agility, 1.0),
                (Finishing, 0.8),
            ],
            Position::St => &[
                (Finishing, 3.0),
                (Positioning, 1.5),
                (Composure, 1.5),
                (BallControl, 1.2),
                (Acceleration, 1.2),
                (Heading, 1.0),
                (Anticipation, 1.0),
                (Dribbling, 0.8),
            ],
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Foot {
    Left,
    Right,
    Both,
}

/// Initial orientation — not a rigid class. Only biases starting attributes
/// and attribute growth affinities.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Archetype {
    InstinctiveScorer,
    Poacher,
    TargetMan,
    TechnicalWinger,
    PacyWinger,
    Playmaker,
    BoxToBox,
    BallWinner,
    BallPlayingDefender,
    Stopper,
    AttackingFullback,
    ShotStopper,
    SweeperKeeper,
}

/// Personality traits (0..100). Influence events, coach perception and growth.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Personality {
    pub ambition: f32,
    pub loyalty: f32,
    pub temperament: f32,
    pub sociability: f32,
    pub resilience: f32,
}

impl Default for Personality {
    fn default() -> Self {
        Self {
            ambition: 50.0,
            loyalty: 50.0,
            temperament: 50.0,
            sociability: 50.0,
            resilience: 50.0,
        }
    }
}

/// Fast-moving state. All values 0..100 except where noted.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DynamicState {
    pub fatigue: f32,
    pub form: f32,
    pub morale: f32,
    pub motivation: f32,
    pub confidence: f32,
    pub coach_confidence: f32,
    pub cohesion: f32,
    pub reputation_local: f32,
    pub reputation_national: f32,
    pub reputation_international: f32,
    pub experience: f32,
    /// Weeks until available again (0 = available).
    pub injury_weeks: u8,
}

impl Default for DynamicState {
    fn default() -> Self {
        Self {
            fatigue: 10.0,
            form: 50.0,
            morale: 60.0,
            motivation: 70.0,
            confidence: 50.0,
            coach_confidence: 50.0,
            cohesion: 40.0,
            reputation_local: 5.0,
            reputation_national: 0.0,
            reputation_international: 0.0,
            experience: 0.0,
            injury_weeks: 0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS, Default)]
#[ts(export)]
pub struct SeasonStats {
    pub appearances: u32,
    pub starts: u32,
    pub minutes: u32,
    pub goals: u32,
    pub assists: u32,
    pub shots: u32,
    pub shots_on_target: u32,
    pub xg: f32,
    pub xa: f32,
    pub key_passes: u32,
    pub rating_sum: f32,
    pub motm: u32,
    pub yellow_cards: u32,
    pub red_cards: u32,
    #[serde(default)]
    pub clean_sheets: u32,
    #[serde(default)]
    pub tackles: u32,
    #[serde(default)]
    pub interceptions: u32,
    #[serde(default)]
    pub saves: u32,
}

impl SeasonStats {
    pub fn avg_rating(&self) -> f32 {
        if self.appearances == 0 {
            0.0
        } else {
            self.rating_sum / self.appearances as f32
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Player {
    pub id: PlayerId,
    pub first_name: String,
    pub last_name: String,
    pub age: u8,
    pub nationality: String,
    pub position: Position,
    pub secondary_position: Option<Position>,
    pub foot: Foot,
    pub shirt_number: u8,
    pub club: Option<ClubId>,
    pub attributes: Attributes,
    /// Hidden, dynamic potential ceiling (0..100). Never sent raw to the UI.
    pub potential: f32,
    pub personality: Personality,
    pub state: DynamicState,
    pub season: SeasonStats,
    pub retired: bool,
}

impl Player {
    pub fn full_name(&self) -> String {
        format!("{} {}", self.first_name, self.last_name)
    }

    /// Ability at a given position, 0..100.
    pub fn ability_at(&self, pos: Position) -> f32 {
        self.attributes.weighted(pos.key_attributes()) * 100.0
    }

    pub fn overall(&self) -> f32 {
        self.ability_at(self.position)
    }

    pub fn is_available(&self) -> bool {
        !self.retired && self.state.injury_weeks == 0
    }
}

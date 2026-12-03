use crate::ids::{ClubId, FixtureId, PlayerId};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct GameDate {
    pub season: u16,
    pub week: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Philosophy {
    Possession,
    CounterAttack,
    Pressing,
    Direct,
    Organised,
    YouthDevelopment,
    ResultsFirst,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Formation {
    F442,
    F433,
    F4231,
}

impl Formation {
    /// Slots of the starting XI in display order (GK first).
    pub fn slots(self) -> [crate::player::Position; 11] {
        use crate::player::Position::*;
        match self {
            Formation::F442 => [Gk, Fb, Cb, Cb, Fb, W, Cm, Cm, W, St, St],
            Formation::F433 => [Gk, Fb, Cb, Cb, Fb, Dm, Cm, Cm, W, St, W],
            Formation::F4231 => [Gk, Fb, Cb, Cb, Fb, Dm, Cm, W, Am, W, St],
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Coach {
    pub name: String,
    pub philosophy: Philosophy,
    pub formation: Formation,
    /// Training quality contribution 0..100.
    pub quality: f32,
    /// How willing to give minutes to young / developing players 0..100.
    pub youth_trust: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Club {
    pub id: ClubId,
    pub name: String,
    pub short_name: String,
    pub city: String,
    pub primary_color: String,
    pub secondary_color: String,
    pub reputation: f32,
    pub facilities: f32,
    pub coach: Coach,
    pub squad: Vec<PlayerId>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct FixtureResult {
    pub home_goals: u8,
    pub away_goals: u8,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Fixture {
    pub id: FixtureId,
    pub week: u8,
    pub home: ClubId,
    pub away: ClubId,
    pub result: Option<FixtureResult>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Competition {
    pub id: String,
    pub name_key: String,
    pub clubs: Vec<ClubId>,
    pub fixtures: Vec<Fixture>,
    pub half_length_minutes: u8,
    pub weeks_in_season: u8,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS, Default)]
#[ts(export)]
pub struct TableRow {
    pub club: ClubId,
    pub played: u8,
    pub won: u8,
    pub drawn: u8,
    pub lost: u8,
    pub goals_for: u16,
    pub goals_against: u16,
    pub points: u16,
}

impl TableRow {
    pub fn goal_difference(&self) -> i32 {
        self.goals_for as i32 - self.goals_against as i32
    }
}

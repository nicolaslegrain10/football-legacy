use crate::attributes::Attr;
use crate::ids::PlayerId;
use crate::player::{Archetype, Foot, Position};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use ts_rs::TS;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Difficulty {
    Narrative,
    Accessible,
    Standard,
    Simulation,
    Expert,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Involvement {
    Low,
    Normal,
    High,
}

/// Pace of the match replay between two interventions (display only, FOO-49).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum ReplaySpeed {
    Slow,
    #[default]
    Normal,
    Fast,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Settings {
    pub difficulty: Difficulty,
    pub involvement: Involvement,
    /// Widens QTE windows.
    pub qte_assist: bool,
    /// Removes time pressure from QTE.
    pub untimed_qte: bool,
    /// Resolve every QTE from attributes (no input required).
    pub auto_qte: bool,
    pub language: String,
    /// Pace of the match replay; absent from older saves (defaults to normal).
    #[serde(default)]
    pub replay_speed: ReplaySpeed,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            difficulty: Difficulty::Standard,
            involvement: Involvement::Normal,
            qte_assist: false,
            untimed_qte: false,
            auto_qte: false,
            language: "fr".into(),
            replay_speed: ReplaySpeed::Normal,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum TrainingFocus {
    Finishing,
    Technique,
    Playmaking,
    Physical,
    Mental,
    Recovery,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Intensity {
    Light,
    Normal,
    Intense,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum ExtraActivity {
    /// Extra individual session: growth, fatigue, coach notices.
    ExtraSession,
    /// Homework and revision: school, family.
    Study,
    /// Time with friends: morale, cohesion.
    Friends,
    /// Rest: recovery.
    Rest,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WeekPlan {
    pub focus: TrainingFocus,
    pub intensity: Intensity,
    pub extra: ExtraActivity,
}

impl Default for WeekPlan {
    fn default() -> Self {
        Self {
            focus: TrainingFocus::Technique,
            intensity: Intensity::Normal,
            extra: ExtraActivity::Study,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct AttrDelta {
    pub attr: Attr,
    pub delta: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TrainingReport {
    pub season: u16,
    pub week: u8,
    pub plan: WeekPlan,
    pub deltas: Vec<AttrDelta>,
    pub fatigue_delta: f32,
    pub morale_delta: f32,
    pub school_delta: f32,
    pub coach_confidence_delta: f32,
    pub notes: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS, Default)]
#[ts(export)]
pub struct Relationship {
    /// -100..100
    pub affinity: f32,
    /// 0..100
    pub trust: f32,
    /// Memorable shared moments (localisation keys).
    pub memories: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct JournalEntry {
    pub season: u16,
    pub week: u8,
    pub age: u8,
    pub key: String,
    pub params: BTreeMap<String, String>,
    /// 1 = minor, 3 = defining moment.
    pub importance: u8,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct NewCareerInput {
    pub first_name: String,
    pub last_name: String,
    pub nationality: String,
    pub hometown: String,
    pub position: Position,
    pub secondary_position: Option<Position>,
    pub foot: Foot,
    pub shirt_number: u8,
    pub archetype: Archetype,
    pub family_background: FamilyBackground,
    pub favourite_club: String,
    pub ambition: Ambition,
    pub seed: u32,
    pub settings: Settings,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum FamilyBackground {
    /// Supportive, modest means — strong family relationship.
    Supportive,
    /// Football family — pressure but knowledge.
    FootballFamily,
    /// Academic family — school matters a lot.
    Academic,
    /// Busy single parent — independence, resilience.
    Independent,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Ambition {
    BecomeLegend,
    PlayForBoyhoodClub,
    PlayAbroad,
    EnjoyTheGame,
}

/// State that only exists for the main character.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Career {
    pub player: PlayerId,
    pub archetype: Archetype,
    pub hometown: String,
    pub family_background: FamilyBackground,
    pub favourite_club: String,
    pub ambition: Ambition,
    /// School results 0..100 (youth phase).
    pub school: f32,
    /// Family relationship 0..100.
    pub family: f32,
    pub relationships: BTreeMap<PlayerId, Relationship>,
    pub flags: Vec<String>,
    pub journal: Vec<JournalEntry>,
    pub plan: WeekPlan,
    pub settings: Settings,
    /// Development phase multiplier (growth spurts / plateaus), hidden.
    pub momentum: f32,
    pub momentum_weeks_left: u8,
    /// One-shot training multiplier granted by events.
    pub training_bonus: f32,
    pub benched_streak: u8,
    pub career_totals: crate::player::SeasonStats,
    pub season_history: Vec<SeasonRecord>,
    /// Personal single-match records (FOO-56). Added after V0.1: defaults empty.
    #[serde(default)]
    pub match_records: MatchRecords,
    pub scout_interest: f32,
    /// Weekly snapshots for progression charts (added after V0.1: defaults empty).
    #[serde(default)]
    pub progress: Vec<ProgressPoint>,
    /// Signed contract (current or starting next season). Added in lot 9.
    #[serde(default)]
    pub contract: Option<crate::employment::PlayerContract>,
    /// Hired agent (data id). Added in lot 9.
    #[serde(default)]
    pub agent: Option<String>,
    /// Previous contracts, oldest first. Added in lot 9.
    #[serde(default)]
    pub contract_history: Vec<crate::employment::PlayerContract>,
    /// Current or announced loan (lot 10).
    #[serde(default)]
    pub loan: Option<crate::employment::Loan>,
    /// Senior international appearances (lot 12).
    #[serde(default)]
    pub international_totals: crate::player::SeasonStats,
    /// Youth international appearances (lot 12).
    #[serde(default)]
    pub youth_international_totals: crate::player::SeasonStats,
    /// International tournaments followed during the career (lot 12).
    #[serde(default)]
    pub tournaments: Vec<crate::employment::TournamentRecord>,
    /// Lot 13: rival, press, sponsors and money.
    #[serde(default)]
    pub rivalry: Option<crate::employment::Rivalry>,
    #[serde(default)]
    pub headlines: Vec<crate::employment::Headline>,
    #[serde(default)]
    pub sponsors: Vec<crate::employment::SponsorDeal>,
    #[serde(default)]
    pub sponsor_offers: Vec<crate::employment::SponsorOffer>,
    #[serde(default)]
    pub finances: crate::employment::Finances,
    /// Titles and awards (lot 14).
    #[serde(default)]
    pub honours: Vec<crate::employment::Honour>,
    /// Season the character retired (lot 14).
    #[serde(default)]
    pub retired_season: Option<u16>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ProgressPoint {
    pub season: u16,
    pub week: u8,
    pub age: u8,
    pub overall: f32,
    pub form: f32,
    /// Key attributes of the character's position at that date.
    pub attributes: BTreeMap<Attr, f32>,
}

impl Career {
    pub fn has_flag(&self, f: &str) -> bool {
        self.flags.iter().any(|x| x == f)
    }
    pub fn set_flag(&mut self, f: &str) {
        if !self.has_flag(f) {
            self.flags.push(f.to_string());
        }
    }
    pub fn clear_flag(&mut self, f: &str) {
        self.flags.retain(|x| x != f);
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SeasonRecord {
    pub season: u16,
    pub age: u8,
    pub club_name: String,
    pub competition_key: String,
    pub league_position: u8,
    pub stats: crate::player::SeasonStats,
    pub overall_end: f32,
    /// Weight of one match of that season (`match_pace` of its competition when
    /// it was played). 1 for records written before seasons had different lengths.
    #[serde(default = "full_pace")]
    pub match_pace: f32,
}

fn full_pace() -> f32 {
    1.0
}

/// One personal single-match record.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct MatchRecordEntry {
    pub value: f32,
    pub season: u16,
    pub opponent: String,
}

/// Personal records over a single match, recorded from simulated match lines.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct MatchRecords {
    pub most_goals: Option<MatchRecordEntry>,
    pub most_assists: Option<MatchRecordEntry>,
    pub best_rating: Option<MatchRecordEntry>,
}

#[cfg(test)]
mod tests {
    use super::*;

    /// FOO-49: a save written before `replay_speed` existed still loads.
    #[test]
    fn settings_without_replay_speed_default_to_normal() {
        let mut v = serde_json::to_value(Settings::default()).unwrap();
        v.as_object_mut().unwrap().remove("replay_speed");
        let s: Settings = serde_json::from_value(v).unwrap();
        assert_eq!(s.replay_speed, ReplaySpeed::Normal);
        let fast: Settings = serde_json::from_value(serde_json::json!({
            "difficulty": "standard", "involvement": "normal", "qte_assist": false,
            "untimed_qte": false, "auto_qte": false, "language": "fr", "replay_speed": "fast"
        }))
        .unwrap();
        assert_eq!(fast.replay_speed, ReplaySpeed::Fast);
    }
}

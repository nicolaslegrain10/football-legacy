//! IPC contracts between the Rust engine (source of truth) and the UI.
//! TypeScript bindings are generated from these types (`cargo test -p fl-domain`).

use crate::attributes::Attributes;
use crate::career::*;
use crate::ids::{ClubId, PlayerId};
use crate::matchday::*;
use crate::player::*;
use crate::world::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use ts_rs::TS;

pub const CONTRACT_VERSION: u32 = 1;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "snake_case")]
#[ts(export)]
pub enum Command {
    GetView,
    NewCareer {
        input: NewCareerInput,
    },
    SetWeekPlan {
        plan: WeekPlan,
    },
    ResolveEvent {
        choice: String,
    },
    AdvanceWeek,
    /// Advance several weeks at once. Always stops on a narrative event or an injury.
    AdvanceUntil {
        target: AdvanceTarget,
    },
    StartMatch,
    MatchChoose {
        action: ActionKind,
    },
    MatchSubmitQte {
        input: QteInput,
    },
    /// Simulate until the next intervention or full time (no pending input).
    MatchContinue,
    /// Let the character's attributes play the rest of the match.
    MatchSimulateRest,
    FinishMatch,
    StartNextSeason,
    UpdateSettings {
        settings: Settings,
    },
    ListSaves,
    Save {
        slot: String,
        label: String,
    },
    Load {
        slot: String,
    },
    DeleteSave {
        slot: String,
    },
    ExportSave {
        slot: String,
    },
    ImportSave {
        slot: String,
        label: String,
        json: String,
    },
    /// Ask the club for other terms (season review only).
    NegotiateOffer {
        offer: u32,
        terms: crate::employment::ContractTerms,
    },
    /// Sign the terms on the table, or turn the offer down.
    AnswerOffer {
        offer: u32,
        accept: bool,
    },
    /// Accept or decline a sponsor offer (season review only).
    AnswerSponsor {
        offer: u32,
        accept: bool,
    },
    /// Choose how the character lives (weekly hub).
    SetLifestyle {
        lifestyle: crate::employment::Lifestyle,
    },
    /// Play at another position (weekly hub or season review).
    ChangePosition {
        position: Position,
    },
    /// Hang up the boots (season review, from 30).
    Retire,
    /// Hall of Fame of every retired career (all saves).
    ListHallOfFame,
    /// Reference data for career creation (FOO-20), returned in `Response.catalog`.
    GetCatalog,
    /// Load the most recent backup copy of a slot (after corruption or deletion).
    RestoreBackup {
        slot: String,
    },
    /// The app is going to the background (mobile) or closing: write the
    /// autosave now if the current phase can be saved. Never fails a match.
    Suspend,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum AdvanceTarget {
    /// Stop on the next match day of the character's team (pre-match screen).
    NextMatch,
    /// Stop at the next narrative event (matches are played automatically).
    NextEvent,
    /// Play everything automatically until the season review.
    SeasonEnd,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ApiError {
    pub code: String,
    pub message: String,
}

impl ApiError {
    pub fn new(code: &str, message: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            message: message.into(),
        }
    }
}

impl std::fmt::Display for ApiError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.code, self.message)
    }
}
impl std::error::Error for ApiError {}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SaveSlotInfo {
    pub slot: String,
    pub label: String,
    pub player_name: String,
    pub season: u16,
    pub week: u8,
    pub age: u8,
    pub engine_version: String,
    pub data_version: String,
    pub saved_at: String,
    pub compatible: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Response {
    pub contract_version: u32,
    pub view: Option<GameView>,
    pub saves: Option<Vec<SaveSlotInfo>>,
    pub notice: Option<String>,
    /// Exported save (JSON) for `export_save`.
    #[serde(default)]
    pub export: Option<String>,
    /// Hall of Fame (lot 14), for `list_hall_of_fame` and `retire`.
    #[serde(default)]
    pub hall_of_fame: Option<Vec<crate::employment::HallOfFameEntry>>,
    /// Reference data from the engine's game data, for `get_catalog` (FOO-20).
    #[serde(default)]
    pub catalog: Option<Catalog>,
}

/// Reference data the UI shows without a career (FOO-20): it comes from the
/// engine's game data, never from TypeScript constants.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Catalog {
    /// Nationalities, in display order.
    pub countries: Vec<CountryView>,
    /// Archetypes offered for each position, the default first.
    pub archetypes: Vec<PositionArchetypes>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CountryView {
    pub code: String,
    pub name_key: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PositionArchetypes {
    pub position: Position,
    pub archetypes: Vec<Archetype>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Phase {
    /// No career loaded.
    Title,
    /// Weekly hub.
    Week,
    /// The character's team plays this week; line-up known.
    PreMatch,
    /// Match in progress (possibly awaiting an intervention).
    Match,
    /// Match finished, report available.
    PostMatch,
    /// Season over, summary available.
    SeasonEnd,
    /// The character has retired: biography and Hall of Fame.
    Retired,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PotentialEstimate {
    /// Scout estimation in stars (0.5..5), deliberately fuzzy.
    pub low: f32,
    pub high: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ProtagonistView {
    pub id: PlayerId,
    pub first_name: String,
    pub last_name: String,
    pub age: u8,
    pub nationality: String,
    pub hometown: String,
    pub position: Position,
    pub secondary_position: Option<Position>,
    pub foot: Foot,
    pub shirt_number: u8,
    pub archetype: Archetype,
    pub attributes: Attributes,
    pub overall: f32,
    pub potential: PotentialEstimate,
    pub state: DynamicState,
    pub personality: Personality,
    pub season: SeasonStats,
    pub career: SeasonStats,
    pub school: f32,
    pub family: f32,
    pub momentum_hint: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PlayerCard {
    pub id: PlayerId,
    pub name: String,
    pub age: u8,
    pub position: Position,
    pub shirt_number: u8,
    pub overall: f32,
    pub form: f32,
    pub is_protagonist: bool,
    pub affinity: Option<f32>,
    pub available: bool,
    pub season: SeasonStats,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ClubView {
    pub id: ClubId,
    pub name: String,
    pub short_name: String,
    pub city: String,
    pub primary_color: String,
    pub secondary_color: String,
    pub reputation: f32,
    pub coach: Coach,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LeagueView {
    pub name_key: String,
    /// 1 = top of the senior pyramid, 0 = youth league.
    pub tier: u8,
    /// Country code of the league (lot 11).
    pub country: String,
    pub promoted: u8,
    pub relegated: u8,
    pub table: Vec<TableRow>,
    pub fixtures: Vec<Fixture>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EventChoiceView {
    pub id: String,
    pub text_key: String,
    pub available: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EventView {
    pub id: String,
    pub category: String,
    pub title_key: String,
    pub text_key: String,
    pub params: BTreeMap<String, String>,
    pub choices: Vec<EventChoiceView>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EventOutcomeView {
    pub event_id: String,
    pub choice_id: String,
    pub outcome_key: String,
    pub params: BTreeMap<String, String>,
    pub effects: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LineupView {
    pub home: Vec<PlayerId>,
    pub away: Vec<PlayerId>,
    pub home_bench: Vec<PlayerId>,
    pub away_bench: Vec<PlayerId>,
    pub protagonist_starts: bool,
    pub coach_reason_key: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct MatchView {
    pub fixture: Fixture,
    pub minute: u8,
    pub total_minutes: u8,
    pub home_goals: u8,
    pub away_goals: u8,
    pub protagonist_side: Side,
    pub protagonist_on_pitch: bool,
    /// Last events of the match (sliding window).
    pub feed: Vec<MatchEvent>,
    /// Absolute index, in the match's events, of `feed[0]`: lets the UI follow
    /// events across views when the window slides.
    pub feed_offset: u32,
    pub home_stats: TeamStats,
    pub away_stats: TeamStats,
    pub intervention: Option<Intervention>,
    pub last_result: Option<InterventionResult>,
    pub finished: bool,
    pub lineup: LineupView,
    /// QTEs played by the character so far (choices without QTE excluded).
    pub qte_played: u8,
    /// QTEs planned for his time on the pitch (`qte_per_90` per 90 minutes,
    /// prorated to the time left when he comes on). After a substitution or a
    /// red card it is lowered to the number of QTEs already played.
    pub qte_target: u8,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Objective {
    pub key: String,
    pub target: f32,
    pub progress: f32,
    pub done: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Award {
    pub key: String,
    pub player: PlayerId,
    pub player_name: String,
    pub club_name: String,
    /// Legacy pre-formatted value (kept for save compatibility).
    pub value: String,
    /// Numeric value, formatted by the UI according to the locale.
    #[serde(default)]
    pub amount: f32,
    #[serde(default)]
    pub decimals: u8,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SeasonSummary {
    pub season: u16,
    pub champion: ClubId,
    pub table: Vec<TableRow>,
    pub protagonist: SeasonStats,
    pub league_position: u8,
    pub awards: Vec<Award>,
    pub coach_review_key: String,
    pub scout_interest: bool,
}

/// Where the character stands in the coach's pecking order at his position.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SquadStatus {
    /// 1 = first choice.
    pub rank: u8,
    /// Starting places at this position in the coach's formation.
    pub slots: u8,
    pub competitors: u8,
    /// Best-ranked competitor ahead of (or just behind) the character.
    pub main_rival: Option<PlayerId>,
    pub key: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct GameView {
    pub phase: Phase,
    pub date: GameDate,
    pub weeks_in_season: u8,
    pub engine_version: String,
    pub data_version: String,
    pub protagonist: ProtagonistView,
    pub club: ClubView,
    pub clubs: Vec<ClubView>,
    pub squad: Vec<PlayerCard>,
    pub players: BTreeMap<PlayerId, String>,
    pub league: LeagueView,
    pub plan: WeekPlan,
    pub last_training: Option<TrainingReport>,
    pub pending_event: Option<EventView>,
    pub last_event_outcome: Option<EventOutcomeView>,
    pub next_fixture: Option<Fixture>,
    pub lineup: Option<LineupView>,
    pub live_match: Option<MatchView>,
    pub last_report: Option<MatchReport>,
    pub journal: Vec<JournalEntry>,
    pub objectives: Vec<Objective>,
    pub squad_status: Option<SquadStatus>,
    pub progress: Vec<crate::career::ProgressPoint>,
    pub season_summary: Option<SeasonSummary>,
    pub settings: Settings,
    /// Contract, agent and offers (lot 9).
    pub contract: crate::employment::ContractView,
    /// The other divisions of the senior pyramid, top first (lot 10).
    pub other_leagues: Vec<LeagueView>,
    /// National team (lot 12).
    pub international: crate::employment::InternationalView,
    /// Team the character plays for in the pending or current match (his club
    /// or his national team).
    pub match_team: Option<ClubId>,
    /// Rival, press, sponsors and money (lot 13).
    pub life: crate::employment::LifeView,
    /// Career story so far (lot 14).
    pub biography: crate::employment::Biography,
    pub position_options: Vec<crate::employment::PositionOption>,
    pub retirement: crate::employment::RetirementView,
    /// Season-by-season history, totals and records, computed by the engine (FOO-56).
    pub career_table: CareerTable,
    /// Career milestones crossed during the match shown in the report.
    pub report_milestones: Vec<JournalEntry>,
}

/// One finished season (one row per `SeasonRecord`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CareerTableRow {
    pub season: u16,
    pub age: u8,
    pub club_name: String,
    pub competition_key: String,
    /// Value of the `{age}` placeholder of the competition label (youth categories).
    pub competition_age: u8,
    pub appearances: u32,
    pub starts: u32,
    pub goals: u32,
    pub assists: u32,
    /// `None` for a season without a match.
    pub avg_rating: Option<f32>,
    pub league_position: u8,
}

/// Totals over a club (or over the whole career when `club_name` is empty).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CareerTotalRow {
    pub club_name: String,
    pub seasons: u16,
    pub appearances: u32,
    pub starts: u32,
    pub goals: u32,
    pub assists: u32,
    pub avg_rating: Option<f32>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct BestSeasonView {
    pub season: u16,
    pub club_name: String,
    pub goals: u32,
    pub avg_rating: Option<f32>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CareerTable {
    pub rows: Vec<CareerTableRow>,
    pub club_totals: Vec<CareerTotalRow>,
    pub total: Option<CareerTotalRow>,
    /// Season with the most goals (then the best rating).
    pub best_season_goals: Option<BestSeasonView>,
    /// Season with the best average rating.
    pub best_season_rating: Option<BestSeasonView>,
    pub match_records: MatchRecords,
}

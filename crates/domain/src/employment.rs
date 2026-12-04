//! Contracts, offers and agents (lot 9). Pure data: the rules that produce,
//! negotiate and accept offers live in `fl-simulation`.

use crate::ids::ClubId;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Role the club commits to in the contract.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum SquadRole {
    /// Young player to develop, few minutes promised.
    Prospect,
    /// Regular squad member.
    Rotation,
    /// First choice.
    Starter,
}

impl SquadRole {
    pub const ALL: [SquadRole; 3] = [SquadRole::Prospect, SquadRole::Rotation, SquadRole::Starter];

    /// Share of the team's league minutes the club promises (0..1).
    pub fn promised_minutes_share(self) -> f32 {
        match self {
            SquadRole::Prospect => 0.15,
            SquadRole::Rotation => 0.40,
            SquadRole::Starter => 0.70,
        }
    }

    pub fn index(self) -> usize {
        self as usize
    }

    pub fn step_down(self) -> SquadRole {
        match self {
            SquadRole::Starter => SquadRole::Rotation,
            _ => SquadRole::Prospect,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum AgentStrategy {
    /// Aims for the most prestigious clubs.
    Prestige,
    /// Aims for a club where the player will play.
    PlayingTime,
    /// Aims for the best salary.
    Money,
}

/// What a contract contains, as negotiated.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ContractTerms {
    pub role: SquadRole,
    /// Length in seasons (1..=4).
    pub years: u8,
    /// Fictional gross monthly salary, in euros.
    pub monthly_wage: u32,
    /// One-season extension the club can trigger at the end of the contract.
    pub extension_clause: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PlayerContract {
    pub club: ClubId,
    pub club_name: String,
    pub terms: ContractTerms,
    /// First season covered by the contract.
    pub start_season: u16,
    /// Last season covered by the contract (inclusive).
    pub end_season: u16,
    pub signed_age: u8,
    /// Agent who negotiated it, if any.
    pub agent: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum OfferStatus {
    /// Can still be negotiated, accepted or turned down.
    Open,
    Signed,
    /// Turned down by the player.
    Rejected,
    /// The club ended the talks.
    Withdrawn,
    /// Closed because another contract was signed.
    Superseded,
    /// Not answered before the new season.
    Expired,
}

/// One round of talks: what the player asked for and what the club answered.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct NegotiationRound {
    pub asked: ContractTerms,
    /// The club's counter-proposal (absent when talks ended or terms were agreed).
    pub answer: Option<ContractTerms>,
    pub message_key: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum OfferKind {
    /// New contract (first contract or renewal).
    #[default]
    Contract,
    /// Another club buys the player's contract and offers him a new one.
    Transfer,
    /// One season at another club; the contract with the parent club goes on.
    Loan,
}

/// A season-long loan (lot 10).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Loan {
    pub parent: ClubId,
    pub club: ClubId,
    pub club_name: String,
    pub season: u16,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ContractOffer {
    pub id: u32,
    #[serde(default)]
    pub kind: OfferKind,
    /// Fictional transfer fee paid to the current club (transfers only).
    #[serde(default)]
    pub transfer_fee: Option<u32>,
    /// Localisation key of the club's league, if it plays in the senior pyramid.
    #[serde(default)]
    pub division_key: Option<String>,
    pub club: ClubId,
    pub club_name: String,
    pub club_color: String,
    /// Offer from the character's current club.
    pub from_current_club: bool,
    /// Terms currently on the table.
    pub terms: ContractTerms,
    pub rounds_used: u8,
    pub max_rounds: u8,
    /// The club will not move any more: accept or decline.
    pub final_offer: bool,
    pub status: OfferStatus,
    pub message_key: String,
    pub history: Vec<NegotiationRound>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct AgentView {
    pub id: String,
    pub name: String,
    pub strategy: AgentStrategy,
    /// 0..100: how many clubs the agent can reach.
    pub network: u8,
    /// 0..100: how far the agent can push a club.
    pub negotiation: u8,
    pub reputation: u8,
    /// Share of the salary paid to the agent.
    pub fee_percent: u8,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ContractView {
    pub current: Option<PlayerContract>,
    pub agent: Option<AgentView>,
    pub offers: Vec<ContractOffer>,
    pub history: Vec<PlayerContract>,
    /// Current or announced loan.
    pub loan: Option<Loan>,
    /// Share of the team's league minutes played this season (0..1).
    pub season_minutes_share: f32,
    /// Share promised by the current contract (0..1).
    pub promised_minutes_share: Option<f32>,
    /// Youngest age at which clubs offer a professional contract.
    pub min_pro_age: u8,
    /// Bounds the UI may offer for a proposal.
    pub min_years: u8,
    pub max_years: u8,
}

// ---------------------------------------------------------------------------
// National teams (lot 12)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum NationalCategory {
    /// Youth national team (15 to 17).
    U17,
    /// Senior national team (18 and over).
    Senior,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum TournamentStage {
    QuarterFinal,
    SemiFinal,
    Final,
    Winner,
}

/// One edition of an international tournament, from the character's point of view.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TournamentRecord {
    pub season: u16,
    pub tournament: String,
    pub name_key: String,
    pub category: NationalCategory,
    pub winner: String,
    pub winner_name: String,
    /// The character's nation took part.
    pub nation_played: bool,
    /// The character was in the squad.
    pub called_up: bool,
    /// Furthest stage reached by the character's nation.
    pub stage: Option<TournamentStage>,
    pub goals: u8,
    pub appearances: u8,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct InternationalView {
    /// Nation the character can represent (None if the data set has no team for it).
    pub nation: Option<String>,
    pub nation_name: Option<String>,
    /// Category he would currently be picked for.
    pub category: NationalCategory,
    /// Week of the season's international window.
    pub window_week: u8,
    /// Would be called up if the window were today.
    pub in_contention: bool,
    pub totals: crate::player::SeasonStats,
    pub youth_totals: crate::player::SeasonStats,
    pub history: Vec<TournamentRecord>,
}

// ---------------------------------------------------------------------------
// Rivalry, media, sponsors, personal life (lot 13)
// ---------------------------------------------------------------------------

/// A rival of the same generation who follows the character's career.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Rivalry {
    pub rival: crate::ids::PlayerId,
    pub since_season: u16,
    /// Matches where both played against each other.
    pub meetings: u16,
    pub wins: u16,
    pub draws: u16,
    pub losses: u16,
    pub my_goals: u16,
    pub rival_goals: u16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Tone {
    Positive,
    Neutral,
    Negative,
}

/// A press headline about the character, produced by a simulated event.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Headline {
    pub season: u16,
    pub week: u8,
    pub key: String,
    pub params: std::collections::BTreeMap<String, String>,
    pub tone: Tone,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum SponsorClause {
    /// Ends if the press turns against the player (3 negative headlines in a season).
    Image,
    /// Ends if the player plays less than 30 % of his team's matches.
    Performance,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SponsorDeal {
    pub brand: String,
    pub brand_name: String,
    /// Fictional yearly amount, in euros.
    pub yearly_amount: u32,
    pub clause: SponsorClause,
    pub start_season: u16,
    pub end_season: u16,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SponsorOffer {
    pub id: u32,
    pub deal: SponsorDeal,
    pub status: OfferStatus,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Lifestyle {
    #[default]
    Modest,
    Comfortable,
    Flashy,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Finances {
    /// Fictional savings, in euros (may go negative). Sent as a JSON number.
    #[ts(type = "number")]
    pub savings: i64,
    pub lifestyle: Lifestyle,
    #[ts(type = "number")]
    pub last_income: i64,
    #[ts(type = "number")]
    pub last_expenses: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RivalView {
    pub rivalry: Rivalry,
    pub name: String,
    pub age: u8,
    pub club_name: String,
    pub club_color: String,
    pub overall: f32,
    pub season_goals: u32,
    pub season_appearances: u32,
    pub season_rating: f32,
    /// Character's feeling towards the rival (-100..100).
    pub affinity: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LifeView {
    pub rival: Option<RivalView>,
    /// 0..100: how much the press follows the character.
    pub media_attention: f32,
    pub headlines: Vec<Headline>,
    pub sponsors: Vec<SponsorDeal>,
    pub sponsor_offers: Vec<SponsorOffer>,
    pub finances: Finances,
    /// Yearly cost of each lifestyle, in the order modest, comfortable, flashy.
    pub lifestyle_costs: Vec<u32>,
    /// Lifestyles the character can choose now.
    pub lifestyle_allowed: Vec<Lifestyle>,
}

// ---------------------------------------------------------------------------
// Ageing, retirement, biography, Hall of Fame (lot 14)
// ---------------------------------------------------------------------------

/// A localised line: a key and its parameters. Parameters whose name ends
/// with `_key` are themselves localisation keys.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct BioLine {
    pub key: String,
    pub params: std::collections::BTreeMap<String, String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Honour {
    pub season: u16,
    pub line: BioLine,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct BioChapter {
    pub title: BioLine,
    pub lines: Vec<BioLine>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Biography {
    pub chapters: Vec<BioChapter>,
    pub honours: Vec<Honour>,
    pub totals: crate::player::SeasonStats,
    pub caps: u32,
    pub international_goals: u32,
    pub best_season: Option<BioLine>,
    /// Legacy score used by the Hall of Fame.
    pub legacy: f32,
    pub retired_season: Option<u16>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct HallOfFameEntry {
    pub career_id: String,
    pub name: String,
    pub nationality: String,
    pub position: crate::player::Position,
    pub retired_season: u16,
    pub retired_age: u8,
    pub seasons: u16,
    pub clubs: Vec<String>,
    pub appearances: u32,
    pub goals: u32,
    pub assists: u32,
    pub caps: u32,
    pub honours: u32,
    pub legacy: f32,
    /// Set by the save store.
    pub recorded_at: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PositionOption {
    pub position: crate::player::Position,
    /// Ability at that position, from the current attributes.
    pub ability: f32,
    pub allowed: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RetirementView {
    /// The character may hang up his boots now (season review, 30 or older).
    pub can_retire: bool,
    /// The character must retire before a new season.
    pub forced: bool,
    pub min_age: u8,
    pub max_age: u8,
}

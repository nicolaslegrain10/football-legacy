//! Complete, serialisable game state. Everything needed to resume a career
//! lives here (including the command log used for replays).

use crate::match_engine::MatchSession;
use crate::narrative::NarrativeState;
use fl_domain::career::{Career, NewCareerInput, TrainingReport};
use fl_domain::contracts::{Command, LineupView, Phase, SeasonSummary};
use fl_domain::matchday::MatchReport;
use fl_domain::player::Player;
use fl_domain::world::{Club, Competition, GameDate};
use fl_domain::{ClubId, PlayerId};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const ENGINE_VERSION: &str = env!("CARGO_PKG_VERSION");
/// Bumped whenever the serialised `GameState` layout changes incompatibly.
pub const STATE_FORMAT: u32 = 1;

pub fn abs_week(d: GameDate) -> u32 {
    d.season as u32 * 64 + d.week as u32
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GameState {
    pub state_format: u32,
    pub engine_version: String,
    pub data_version: String,
    pub seed: u64,
    /// Creation parameters (with the command log, enough to replay the career).
    pub origin: NewCareerInput,
    pub date: GameDate,
    pub phase: Phase,
    pub players: BTreeMap<PlayerId, Player>,
    pub clubs: Vec<Club>,
    pub competition: Competition,
    pub club: ClubId,
    pub career: Career,
    pub narrative: NarrativeState,
    pub lineup: Option<LineupView>,
    pub session: Option<MatchSession>,
    pub last_report: Option<MatchReport>,
    pub last_training: Option<TrainingReport>,
    pub season_summary: Option<SeasonSummary>,
    pub next_player_id: PlayerId,
    /// Contract offers of the current season review, with the clubs' hidden limits (lot 9).
    #[serde(default)]
    pub offers: Vec<crate::employment::OfferState>,
    /// Senior divisions simulated in the background (lot 10).
    #[serde(default)]
    pub leagues: Vec<Competition>,
    /// National teams and the current international match (lot 12).
    #[serde(default)]
    pub international: crate::international::InternationalState,
    /// Gameplay commands applied since the career started (replay log).
    pub command_log: Vec<Command>,
}

impl GameState {
    pub fn protagonist(&self) -> &Player {
        &self.players[&self.career.player]
    }
    pub fn protagonist_mut(&mut self) -> &mut Player {
        self.players
            .get_mut(&self.career.player)
            .expect("protagonist exists")
    }
    pub fn club_ref(&self) -> &Club {
        self.club_by_id(self.club)
    }
    pub fn club_by_id(&self, id: ClubId) -> &Club {
        self.clubs.iter().find(|c| c.id == id).expect("club exists")
    }
    pub fn club_by_id_mut(&mut self, id: ClubId) -> &mut Club {
        self.clubs
            .iter_mut()
            .find(|c| c.id == id)
            .expect("club exists")
    }
}

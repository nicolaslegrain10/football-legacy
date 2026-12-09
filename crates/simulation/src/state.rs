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

/// Upper bounds on the collections of a loaded save. Far above anything a
/// real career produces (see `tests/validate.rs`), low enough to refuse a
/// hand-crafted file that would exhaust memory or time.
pub mod limits {
    pub const PLAYERS: usize = 100_000;
    pub const CLUBS: usize = 4_000;
    pub const SQUAD: usize = 500;
    pub const COMPETITIONS: usize = 256;
    pub const FIXTURES: usize = 20_000;
    pub const OFFERS: usize = 1_000;
    pub const NATIONAL_TEAMS: usize = 1_000;
    pub const COMMAND_LOG: usize = 5_000_000;
    pub const JOURNAL: usize = 500_000;
    pub const RELATIONSHIPS: usize = 100_000;
    pub const MATCH_PLAYERS: usize = 200;
}

fn bounded(what: &str, len: usize, max: usize) -> Result<(), String> {
    if len > max {
        Err(format!("{what}: {len} entries (max {max})"))
    } else {
        Ok(())
    }
}

impl GameState {
    /// Checks the invariants the engine relies on (references between
    /// players, clubs, competitions, offers and the current match, and the
    /// size of the collections). Called on every save imported or loaded, so
    /// that an altered or damaged file is refused instead of making the
    /// engine panic later. Linear in the size of the state.
    pub fn validate(&self) -> Result<(), String> {
        use std::collections::BTreeSet;

        // Sizes first: everything below is linear in them.
        bounded("players", self.players.len(), limits::PLAYERS)?;
        bounded("clubs", self.clubs.len(), limits::CLUBS)?;
        bounded("leagues", self.leagues.len(), limits::COMPETITIONS)?;
        bounded("offers", self.offers.len(), limits::OFFERS)?;
        bounded(
            "national teams",
            self.international.teams.len(),
            limits::NATIONAL_TEAMS,
        )?;
        bounded("command log", self.command_log.len(), limits::COMMAND_LOG)?;
        bounded("journal", self.career.journal.len(), limits::JOURNAL)?;
        bounded(
            "relationships",
            self.career.relationships.len(),
            limits::RELATIONSHIPS,
        )?;

        // Players.
        for (id, p) in &self.players {
            if p.id != *id {
                return Err(format!("player {id} stored under another id ({})", p.id));
            }
            if *id >= self.next_player_id {
                return Err(format!(
                    "player id {id} not below next_player_id {}",
                    self.next_player_id
                ));
            }
        }
        if !self.players.contains_key(&self.career.player) {
            return Err(format!("protagonist {} missing", self.career.player));
        }

        // Clubs.
        let mut clubs = BTreeSet::new();
        for c in &self.clubs {
            if !clubs.insert(c.id) {
                return Err(format!("duplicate club {}", c.id));
            }
            bounded("squad", c.squad.len(), limits::SQUAD)?;
            if let Some(pid) = c.squad.iter().find(|p| !self.players.contains_key(p)) {
                return Err(format!("club {} lists unknown player {pid}", c.id));
            }
        }
        let club = |id: ClubId, what: &str| -> Result<(), String> {
            if clubs.contains(&id) {
                Ok(())
            } else {
                Err(format!("{what} references unknown club {id}"))
            }
        };
        club(self.club, "current club")?;
        for p in self.players.values() {
            if let Some(c) = p.club {
                club(c, &format!("player {}", p.id))?;
            }
        }

        // Signed contract (current or starting next season) and announced
        // loan: the engine moves the protagonist to these clubs. A loan of a
        // past season is history and is not checked.
        if let Some(c) = &self.career.contract {
            club(c.club, "contract")?;
        }
        if let Some(l) = &self.career.loan {
            if l.season >= self.date.season {
                club(l.club, "loan")?;
                club(l.parent, "loan parent")?;
            }
        }

        // Competitions.
        for comp in std::iter::once(&self.competition).chain(&self.leagues) {
            let what = format!("competition {}", comp.id);
            bounded(&what, comp.clubs.len(), limits::CLUBS)?;
            bounded(&what, comp.fixtures.len(), limits::FIXTURES)?;
            for c in &comp.clubs {
                club(*c, &what)?;
            }
            for f in &comp.fixtures {
                club(f.home, &what)?;
                club(f.away, &what)?;
            }
        }

        // Contract offers and national teams.
        for o in &self.offers {
            club(o.offer.club, &format!("offer {}", o.offer.id))?;
        }
        for t in &self.international.teams {
            club(t.club, &format!("national team {}", t.code))?;
        }
        if let Some(c) = self.international.current {
            club(c, "current national team")?;
        }

        // Match in progress.
        if let Some(m) = &self.session {
            club(m.fixture.home, "match")?;
            club(m.fixture.away, "match")?;
            let player = |id: &PlayerId| -> Result<(), String> {
                if self.players.contains_key(id) {
                    Ok(())
                } else {
                    Err(format!("match references unknown player {id}"))
                }
            };
            bounded("match lines", m.lines.len(), limits::MATCH_PLAYERS)?;
            m.lines.keys().try_for_each(player)?;
            for side in &m.sides {
                club(side.club, "match side")?;
                bounded("match side", side.on_pitch.len(), limits::MATCH_PLAYERS)?;
                bounded("match bench", side.bench.len(), limits::MATCH_PLAYERS)?;
                side.on_pitch.iter().map(|o| &o.id).try_for_each(player)?;
                side.bench.iter().try_for_each(player)?;
            }
            match m.protagonist {
                Some(me) => player(&me)?,
                None if m.protagonist_side.is_some() || m.pending.is_some() => {
                    return Err(
                        "match has a protagonist side or intervention but no protagonist".into(),
                    )
                }
                None => {}
            }
        }
        Ok(())
    }
}

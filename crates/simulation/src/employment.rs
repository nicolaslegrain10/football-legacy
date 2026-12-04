//! First professional contracts, agents and negotiation (lot 9).
//!
//! Every rule is deterministic: offers depend only on the game state, and the
//! club's answer to a proposal depends only on its hidden limits. No RNG is
//! consumed here except to create clubs that do not exist yet.

use crate::career::{ensure_competition_clubs, journal, transfer_protagonist};
use crate::data::{AgentDef, ClubDef, CompetitionDef, GameData};
use crate::rng::Rng;
use crate::state::GameState;
use fl_domain::contracts::Phase;
use fl_domain::employment::*;
use serde::{Deserialize, Serialize};

/// Youngest age at which a professional contract can be offered.
pub const MIN_PRO_AGE: u8 = 17;
pub const MAX_YEARS: u8 = 4;
/// Negotiation skill of a player without an agent.
const SOLO_NEGOTIATION: u8 = 30;

/// What the club is ready to concede. Never sent to the UI.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OfferLimits {
    pub best_role: SquadRole,
    /// Highest monthly wage for each role (indexed by `SquadRole::index`).
    pub max_wage: [u32; 3],
    /// Opening wage for each role.
    pub base_wage: [u32; 3],
    pub min_years: u8,
    pub clause_allowed: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OfferState {
    pub offer: ContractOffer,
    pub limits: OfferLimits,
}

pub fn agent_def(s: &GameState) -> Option<&'static AgentDef> {
    let id = s.career.agent.as_ref()?;
    GameData::embedded().agents.iter().find(|a| &a.id == id)
}

fn club_def(name: &str) -> Option<&'static ClubDef> {
    GameData::embedded().clubs.iter().find(|c| c.name == name)
}

/// Competitions whose clubs can offer professional contracts.
fn pro_competitions() -> impl Iterator<Item = &'static CompetitionDef> {
    GameData::embedded()
        .competitions
        .iter()
        .filter(|c| c.pro_contracts)
}

fn competition_of(club_key: &str) -> Option<&'static CompetitionDef> {
    pro_competitions().find(|c| c.clubs.iter().any(|k| k == club_key))
}

/// Level the club expects from a new professional.
pub fn club_threshold(c: &ClubDef) -> f32 {
    c.squad_level + 5.0
}

/// How a club rates the character (overall, form, last season; the current
/// club also weighs the coach's confidence).
pub fn evaluation(s: &GameState, c: &ClubDef) -> f32 {
    let p = s.protagonist();
    let mut e = p.overall() + (p.state.form - 50.0) * 0.05;
    if p.season.appearances > 0 {
        e += (p.season.avg_rating() - 6.5) * 4.0;
    }
    if s.club_ref().name == c.name {
        e += (p.state.coach_confidence - 50.0) * 0.1;
    }
    e
}

/// Best role a club with this margin would grant (None: no contract).
pub fn role_for_margin(margin: f32) -> Option<SquadRole> {
    if margin >= 8.0 {
        Some(SquadRole::Starter)
    } else if margin >= 4.0 {
        Some(SquadRole::Rotation)
    } else if margin >= 0.0 {
        Some(SquadRole::Prospect)
    } else {
        None
    }
}

fn round50(v: f32) -> u32 {
    ((v / 50.0).round() * 50.0).max(50.0) as u32
}

fn negotiation_skill(s: &GameState) -> u8 {
    agent_def(s)
        .map(|a| a.negotiation)
        .unwrap_or(SOLO_NEGOTIATION)
}

fn limits_for(s: &GameState, c: &ClubDef, margin: f32, best: SquadRole) -> OfferLimits {
    let strategy = agent_def(s).map(|a| a.strategy);
    let money = if strategy == Some(AgentStrategy::Money) {
        1.1
    } else {
        1.0
    };
    let role_mult = [1.0, 1.3, 1.7];
    let base = |r: SquadRole| {
        round50(
            (900.0 + margin.max(0.0) * 120.0 + c.reputation * 10.0) * role_mult[r.index()] * money,
        )
    };
    let push = 1.12 + negotiation_skill(s) as f32 / 100.0 * 0.25;
    let base_wage = SquadRole::ALL.map(base);
    OfferLimits {
        best_role: best,
        max_wage: base_wage.map(|w| round50(w as f32 * push)),
        base_wage,
        min_years: if best >= SquadRole::Rotation { 2 } else { 1 },
        clause_allowed: margin >= 6.0,
    }
}

fn opening_terms(l: &OfferLimits) -> ContractTerms {
    let role = if l.best_role == SquadRole::Prospect {
        SquadRole::Prospect
    } else {
        l.best_role.step_down()
    };
    ContractTerms {
        role,
        years: 3,
        monthly_wage: round50(l.base_wage[role.index()] as f32 * 0.92),
        extension_clause: false,
    }
}

/// Number of outside clubs the character's representation reaches.
fn reach(s: &GameState) -> usize {
    match agent_def(s) {
        None => (s.career.scout_interest >= 50.0) as usize,
        Some(a) if a.network < 50 => 1,
        Some(a) if a.network < 75 => 2,
        Some(_) => 3,
    }
}

/// Season review: promise check, clause, offers or release.
pub fn season_end(s: &mut GameState) {
    s.offers.clear();
    check_promise(s);
    let season = s.date.season;
    if let Some(c) = s.career.contract.clone() {
        if c.end_season > season {
            return;
        }
        let current = club_def(&s.club_ref().name);
        let still_wanted = current
            .map(|d| evaluation(s, d) >= club_threshold(d))
            .unwrap_or(false);
        if c.terms.extension_clause && still_wanted && c.club == s.club {
            let mut ext = c.clone();
            ext.end_season += 1;
            ext.terms.extension_clause = false;
            s.career.contract = Some(ext);
            let club = c.club_name.clone();
            journal(s, "journal.clause_extended", &[("club", club)], 2);
            return;
        }
    } else if s.protagonist().age < MIN_PRO_AGE {
        return;
    }
    generate_offers(s);
}

fn check_promise(s: &mut GameState) {
    let Some(c) = s.career.contract.clone() else {
        return;
    };
    if c.start_season > s.date.season || c.club != s.club {
        return;
    }
    let share = minutes_share(s);
    if share < c.terms.role.promised_minutes_share() * 0.6 {
        let p = s.protagonist_mut();
        p.state.morale = (p.state.morale - 8.0).max(0.0);
        journal(
            s,
            "journal.promise_broken",
            &[("club", c.club_name.clone())],
            2,
        );
    }
}

/// Share of the team's league minutes the character played this season.
pub fn minutes_share(s: &GameState) -> f32 {
    let played = s
        .competition
        .fixtures
        .iter()
        .filter(|f| f.result.is_some() && (f.home == s.club || f.away == s.club))
        .count() as f32;
    if played == 0.0 {
        return 0.0;
    }
    let total = played * s.competition.half_length_minutes as f32 * 2.0;
    (s.protagonist().season.minutes as f32 / total).min(1.0)
}

fn generate_offers(s: &mut GameState) {
    let data = GameData::embedded();
    let mut rng = Rng::stream(s.seed, "contract-clubs", &[s.date.season as u64]);
    // Make sure every club that could make an offer exists in the world.
    for def in pro_competitions() {
        ensure_competition_clubs(s, def, &mut rng);
    }
    let my_name = s.club_ref().name.clone();
    let current_def = club_def(&my_name).filter(|d| competition_of(&d.key).is_some());
    let leniency = match agent_def(s).map(|a| a.strategy) {
        Some(AgentStrategy::PlayingTime) => 3.0,
        _ => 0.0,
    };
    let network_bonus = agent_def(s)
        .map(|a| a.network as f32 / 100.0 * 3.0)
        .unwrap_or(0.0);

    let mut candidates: Vec<(&'static ClubDef, bool)> = Vec::new();
    if let Some(d) = current_def {
        candidates.push((d, true));
    }
    let mut outside: Vec<&'static ClubDef> = pro_competitions()
        .flat_map(|c| c.clubs.iter())
        .filter_map(|k| data.clubs.iter().find(|c| &c.key == k))
        .filter(|c| c.name != my_name)
        .collect();
    match agent_def(s).map(|a| a.strategy) {
        Some(AgentStrategy::PlayingTime) => outside.sort_by(|a, b| {
            a.squad_level
                .total_cmp(&b.squad_level)
                .then(a.key.cmp(&b.key))
        }),
        _ => outside.sort_by(|a, b| {
            b.reputation
                .total_cmp(&a.reputation)
                .then(a.key.cmp(&b.key))
        }),
    }
    candidates.extend(outside.into_iter().take(reach(s)).map(|c| (c, false)));

    let mut next_id = 1;
    let mut current_offered = false;
    for (def, is_current) in candidates {
        let margin = evaluation(s, def) - club_threshold(def) + leniency;
        let effective = if is_current {
            margin
        } else {
            margin + network_bonus
        };
        let Some(best) = role_for_margin(effective) else {
            continue;
        };
        let limits = limits_for(s, def, margin, best);
        let club = s
            .clubs
            .iter()
            .find(|c| c.name == def.name)
            .expect("created above");
        let max_rounds = 2 + (negotiation_skill(s) >= 60) as u8;
        let offer = ContractOffer {
            id: next_id,
            club: club.id,
            club_name: club.name.clone(),
            club_color: club.primary_color.clone(),
            from_current_club: is_current,
            terms: opening_terms(&limits),
            rounds_used: 0,
            max_rounds,
            final_offer: false,
            status: OfferStatus::Open,
            message_key: if is_current {
                "offer.message.current"
            } else {
                "offer.message.outside"
            }
            .into(),
            history: vec![],
        };
        next_id += 1;
        current_offered |= is_current;
        s.offers.push(OfferState { offer, limits });
    }

    if let Some(d) = current_def {
        if !current_offered && s.career.contract.is_none() {
            let margin = evaluation(s, d) - club_threshold(d);
            let key = if margin >= -4.0 {
                "journal.academy_extension"
            } else {
                "journal.released"
            };
            if key == "journal.released" {
                s.career.set_flag("released");
            }
            journal(s, key, &[("club", my_name.clone())], 3);
        }
    }
    if !s.offers.is_empty() {
        journal(
            s,
            "journal.contract_offers",
            &[("count", s.offers.len().to_string())],
            2,
        );
    }
}

fn offer_mut(s: &mut GameState, id: u32) -> Result<&mut OfferState, String> {
    if s.phase != Phase::SeasonEnd {
        return Err("offers can only be handled in the season review".into());
    }
    let o = s
        .offers
        .iter_mut()
        .find(|o| o.offer.id == id)
        .ok_or_else(|| format!("unknown offer {id}"))?;
    if o.offer.status != OfferStatus::Open {
        return Err("this offer is closed".into());
    }
    Ok(o)
}

fn acceptable(l: &OfferLimits, t: &ContractTerms) -> bool {
    t.role <= l.best_role
        && t.monthly_wage <= l.max_wage[t.role.index()]
        && (l.min_years..=MAX_YEARS).contains(&t.years)
        && (!t.extension_clause || l.clause_allowed)
}

/// The character asks for other terms; the club agrees, counters or ends the talks.
pub fn negotiate(s: &mut GameState, id: u32, asked: &ContractTerms) -> Result<(), String> {
    if !(1..=MAX_YEARS).contains(&asked.years) || asked.monthly_wage > 1_000_000 {
        return Err("invalid terms".into());
    }
    let o = offer_mut(s, id)?;
    if o.offer.final_offer {
        return Err("final offer: accept or decline".into());
    }
    let l = o.limits.clone();
    o.offer.rounds_used += 1;
    if acceptable(&l, asked) {
        o.offer.terms = asked.clone();
        o.offer.history.push(NegotiationRound {
            asked: asked.clone(),
            answer: None,
            message_key: "negotiation.agreed".into(),
        });
        return sign(s, id);
    }
    let role = asked.role.min(l.best_role);
    let cap = l.max_wage[role.index()];
    let excessive = asked.role.index() >= l.best_role.index() + 2
        || asked.monthly_wage as f32 > cap as f32 * 1.5;
    if excessive {
        // An unrealistic demand costs one more round of the club's patience.
        o.offer.rounds_used += 1;
    }
    if o.offer.rounds_used > o.offer.max_rounds {
        o.offer.status = OfferStatus::Withdrawn;
        o.offer.message_key = "negotiation.walked_away".into();
        o.offer.history.push(NegotiationRound {
            asked: asked.clone(),
            answer: None,
            message_key: "negotiation.walked_away".into(),
        });
        let club = o.offer.club_name.clone();
        journal(s, "journal.talks_failed", &[("club", club)], 1);
        return Ok(());
    }
    let last = o.offer.rounds_used == o.offer.max_rounds;
    let target = asked.monthly_wage.min(cap);
    let previous = if o.offer.terms.role == role {
        o.offer.terms.monthly_wage
    } else {
        round50(l.base_wage[role.index()] as f32 * 0.92)
    };
    let wage = if last || target <= previous {
        target
    } else {
        round50((previous + target) as f32 / 2.0).min(target)
    };
    let counter = ContractTerms {
        role,
        years: asked.years.clamp(l.min_years, MAX_YEARS),
        monthly_wage: wage,
        extension_clause: asked.extension_clause && l.clause_allowed,
    };
    let key = if last {
        "negotiation.final_offer"
    } else if excessive {
        "negotiation.unrealistic"
    } else {
        "negotiation.counter"
    };
    o.offer.terms = counter.clone();
    o.offer.final_offer = last;
    o.offer.message_key = key.into();
    o.offer.history.push(NegotiationRound {
        asked: asked.clone(),
        answer: Some(counter),
        message_key: key.into(),
    });
    Ok(())
}

pub fn answer(s: &mut GameState, id: u32, accept: bool) -> Result<(), String> {
    let o = offer_mut(s, id)?;
    if accept {
        return sign(s, id);
    }
    o.offer.status = OfferStatus::Rejected;
    o.offer.message_key = "offer.message.rejected".into();
    Ok(())
}

fn sign(s: &mut GameState, id: u32) -> Result<(), String> {
    let season = s.date.season;
    let age = s.protagonist().age;
    let agent = s.career.agent.clone();
    let o = s
        .offers
        .iter_mut()
        .find(|o| o.offer.id == id)
        .ok_or("unknown offer")?;
    o.offer.status = OfferStatus::Signed;
    o.offer.message_key = "negotiation.agreed".into();
    let terms = o.offer.terms.clone();
    let contract = PlayerContract {
        club: o.offer.club,
        club_name: o.offer.club_name.clone(),
        terms: terms.clone(),
        start_season: season + 1,
        end_season: season + terms.years as u16,
        signed_age: age,
        agent,
    };
    // A single contract at a time: every other open offer is closed.
    for other in s.offers.iter_mut() {
        if other.offer.id != id && other.offer.status == OfferStatus::Open {
            other.offer.status = OfferStatus::Superseded;
            other.offer.message_key = "offer.message.superseded".into();
        }
    }
    if let Some(old) = s.career.contract.take() {
        s.career.contract_history.push(old);
    }
    s.career.contract = Some(contract.clone());
    s.career.clear_flag("released");
    let key = match terms.role {
        SquadRole::Prospect => "journal.contract_signed.prospect",
        SquadRole::Rotation => "journal.contract_signed.rotation",
        SquadRole::Starter => "journal.contract_signed.starter",
    };
    journal(
        s,
        key,
        &[
            ("club", contract.club_name.clone()),
            ("until", contract.end_season.to_string()),
        ],
        3,
    );
    Ok(())
}

/// Start of a new season: unanswered offers expire, a contract with another
/// club moves the character, and the promised role sets the coach's trust.
/// Returns true if the character changed club.
pub fn new_season(s: &mut GameState, first_fixture_id: fl_domain::FixtureId) -> bool {
    for o in s.offers.iter_mut() {
        if o.offer.status == OfferStatus::Open {
            o.offer.status = OfferStatus::Expired;
        }
    }
    s.offers.clear();
    let season = s.date.season + 1;
    let Some(c) = s.career.contract.clone() else {
        return false;
    };
    if c.start_season != season {
        return false;
    }
    let mut moved = false;
    if c.club != s.club {
        let name = c.club_name.clone();
        if let Some(def) = club_def(&name).and_then(|d| competition_of(&d.key)) {
            let mut rng = Rng::stream(s.seed, "contract-move", &[season as u64]);
            let ids = ensure_competition_clubs(s, def, &mut rng);
            transfer_protagonist(s, c.club, def, &ids, first_fixture_id, &mut rng);
            s.career.set_flag("academy_joined");
            s.career.clear_flag("academy_join");
            journal(s, "journal.joined_club", &[("club", name)], 3);
            moved = true;
        }
    }
    let floor = [42.0, 55.0, 66.0][c.terms.role.index()];
    let p = s.protagonist_mut();
    p.state.coach_confidence = p.state.coach_confidence.max(floor);
    moved
}

pub fn view(s: &GameState) -> ContractView {
    ContractView {
        current: s.career.contract.clone(),
        agent: agent_def(s).map(|a| AgentView {
            id: a.id.clone(),
            name: a.name.clone(),
            strategy: a.strategy,
            network: a.network,
            negotiation: a.negotiation,
            reputation: a.reputation,
            fee_percent: a.fee_percent,
        }),
        offers: s.offers.iter().map(|o| o.offer.clone()).collect(),
        history: s.career.contract_history.clone(),
        season_minutes_share: minutes_share(s),
        promised_minutes_share: s
            .career
            .contract
            .as_ref()
            .map(|c| c.terms.role.promised_minutes_share()),
        min_pro_age: MIN_PRO_AGE,
        min_years: 1,
        max_years: MAX_YEARS,
    }
}

/// Hire an agent (narrative effect).
pub fn hire_agent(s: &mut GameState, id: &str) -> bool {
    let Some(a) = GameData::embedded().agents.iter().find(|a| a.id == id) else {
        return false;
    };
    s.career.agent = Some(a.id.clone());
    s.career.set_flag("has_agent");
    journal(s, "journal.agent_hired", &[("agent", a.name.clone())], 2);
    true
}

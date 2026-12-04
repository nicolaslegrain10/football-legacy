//! First professional contracts, agents and negotiation (lot 9).
//!
//! Every rule is deterministic: offers depend only on the game state, and the
//! club's answer to a proposal depends only on its hidden limits. No RNG is
//! consumed here except to create clubs that do not exist yet.

use crate::career::{ensure_competition_clubs, journal, transfer_protagonist};
use crate::data::{AgentDef, ClubDef, CompetitionDef, GameData};
use crate::pyramid;
use crate::rng::Rng;
use crate::state::GameState;
use fl_domain::contracts::Phase;
use fl_domain::employment::*;
use fl_domain::ClubId;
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

/// Competition a club plays in: its senior division if any, else its youth league.
pub fn club_competition(s: &GameState, club: ClubId) -> Option<&'static CompetitionDef> {
    if let Some(d) = pyramid::division_of(s, club) {
        return Some(d);
    }
    let name = &s.clubs.iter().find(|c| c.id == club)?.name;
    let key = &club_def(name)?.key;
    GameData::embedded()
        .competitions
        .iter()
        .find(|c| c.tier == 0 && c.clubs.iter().any(|k| k == key))
}

fn makes_offers(s: &GameState, club: ClubId) -> bool {
    club_competition(s, club)
        .map(|c| c.pro_contracts)
        .unwrap_or(false)
}

fn club_id_by_key(s: &GameState, key: &str) -> Option<ClubId> {
    let name = &GameData::embedded()
        .clubs
        .iter()
        .find(|c| c.key == key)?
        .name;
    s.clubs.iter().find(|c| &c.name == name).map(|c| c.id)
}

/// Where a player without a professional club lands: the strongest club of the
/// lowest senior division.
fn amateur_landing(s: &GameState) -> Option<ClubId> {
    let country = pyramid::home_country(s);
    let lowest = pyramid::tier_defs()
        .into_iter()
        .filter(|d| d.country == country)
        .max_by_key(|d| d.tier)?;
    s.clubs
        .iter()
        .filter(|c| pyramid::division_of(s, c.id).map(|d| d.id == lowest.id) == Some(true))
        .filter_map(|c| club_def(&c.name).map(|d| (c.id, d.squad_level)))
        .max_by(|a, b| a.1.total_cmp(&b.1).then(b.0.cmp(&a.0)))
        .map(|x| x.0)
}

fn club_country(s: &GameState, club: ClubId) -> String {
    club_competition(s, club)
        .map(|c| c.country.clone())
        .unwrap_or_else(|| crate::data::HOME_COUNTRY.to_string())
}

/// Senior clubs pay more than academies.
fn wage_scale(s: &GameState, club: ClubId) -> f32 {
    match pyramid::division_of(s, club).map(|d| d.tier) {
        Some(1) => 2.0,
        Some(2) => 1.3,
        _ => 1.0,
    }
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

fn limits_for(s: &GameState, c: &ClubDef, scale: f32, margin: f32, best: SquadRole) -> OfferLimits {
    let strategy = agent_def(s).map(|a| a.strategy);
    let money = if strategy == Some(AgentStrategy::Money) {
        1.1
    } else {
        1.0
    };
    let role_mult = [1.0, 1.3, 1.7];
    let base = |r: SquadRole| {
        round50(
            (900.0 + margin.max(0.0) * 120.0 + c.reputation * 10.0)
                * role_mult[r.index()]
                * money
                * scale,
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
    if s.protagonist().age < MIN_PRO_AGE {
        return;
    }
    ensure_offer_clubs(s);
    let on_loan = s.career.loan.as_ref().map(|l| l.season == season) == Some(true);
    match s.career.contract.clone() {
        Some(c) if c.end_season > season => {
            if !on_loan {
                transfer_offers(s, &c);
                loan_offer(s, &c);
            }
        }
        Some(c) => {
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
            contract_offers(s);
        }
        None => contract_offers(s),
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

/// Every club that could make an offer exists in the world.
fn ensure_offer_clubs(s: &mut GameState) {
    let mut rng = Rng::stream(s.seed, "contract-clubs", &[s.date.season as u64]);
    for def in pro_competitions() {
        ensure_competition_clubs(s, def, &mut rng);
    }
    pyramid::ensure_clubs(s);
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

struct Candidate {
    club: ClubId,
    def: &'static ClubDef,
    margin: f32,
    effective: f32,
}

/// Outside clubs able to sign the character, as the agent would pitch them.
fn outside_candidates(
    s: &GameState,
    min_effective: f32,
    filter: impl Fn(&Candidate) -> bool,
) -> Vec<Candidate> {
    let leniency = match agent_def(s).map(|a| a.strategy) {
        Some(AgentStrategy::PlayingTime) => 3.0,
        _ => 0.0,
    };
    let network_bonus = agent_def(s)
        .map(|a| a.network as f32 / 100.0 * 3.0)
        .unwrap_or(0.0);
    // Only a well-connected agent reaches clubs abroad.
    let abroad_reachable = agent_def(s).map(|a| a.network >= 60).unwrap_or(false);
    let home = pyramid::home_country(s);
    let adult = s.protagonist().age >= 18;
    let mut v: Vec<Candidate> = s
        .clubs
        .iter()
        .filter(|c| c.id != s.club && makes_offers(s, c.id))
        // Academies (youth leagues) do not sign adults.
        .filter(|c| !adult || club_competition(s, c.id).map(|d| d.tier > 0) == Some(true))
        .filter(|c| abroad_reachable || club_country(s, c.id) == home)
        .filter_map(|c| {
            let def = club_def(&c.name)?;
            let margin = evaluation(s, def) - club_threshold(def) + leniency;
            Some(Candidate {
                club: c.id,
                def,
                margin,
                effective: margin + network_bonus,
            })
        })
        .filter(|c| c.effective >= min_effective && filter(c))
        .collect();
    match agent_def(s).map(|a| a.strategy) {
        Some(AgentStrategy::PlayingTime) => v.sort_by(|a, b| {
            b.margin
                .total_cmp(&a.margin)
                .then(a.def.key.cmp(&b.def.key))
        }),
        _ => v.sort_by(|a, b| {
            b.def
                .reputation
                .total_cmp(&a.def.reputation)
                .then(a.def.key.cmp(&b.def.key))
        }),
    }
    v.truncate(reach(s));
    v
}

fn push_offer(
    s: &mut GameState,
    club: ClubId,
    kind: OfferKind,
    terms: ContractTerms,
    limits: OfferLimits,
    fee: Option<u32>,
    from_current: bool,
) {
    let id = s.offers.len() as u32 + 1;
    let c = s.club_by_id(club);
    let division_key = pyramid::division_of(s, club).map(|d| d.name_key.clone());
    let max_rounds = if kind == OfferKind::Loan {
        0
    } else {
        2 + (negotiation_skill(s) >= 60) as u8
    };
    let message_key = match (kind, from_current) {
        (OfferKind::Loan, _) => "offer.message.loan",
        (OfferKind::Transfer, _) => "offer.message.transfer",
        (_, true) => "offer.message.current",
        (_, false) => "offer.message.outside",
    };
    let offer = ContractOffer {
        id,
        kind,
        transfer_fee: fee,
        division_key,
        club,
        club_name: c.name.clone(),
        club_color: c.primary_color.clone(),
        from_current_club: from_current,
        terms,
        rounds_used: 0,
        max_rounds,
        final_offer: kind == OfferKind::Loan,
        status: OfferStatus::Open,
        message_key: message_key.into(),
        history: vec![],
    };
    s.offers.push(OfferState { offer, limits });
}

fn contract_offers(s: &mut GameState) {
    let my_name = s.club_ref().name.clone();
    let my_club = s.club;
    let mut current_offered = false;
    if makes_offers(s, my_club) {
        if let Some(d) = club_def(&my_name) {
            let margin = evaluation(s, d) - club_threshold(d);
            if let Some(best) = role_for_margin(margin) {
                let limits = limits_for(s, d, wage_scale(s, my_club), margin, best);
                let terms = opening_terms(&limits);
                push_offer(s, my_club, OfferKind::Contract, terms, limits, None, true);
                current_offered = true;
            }
        }
    }
    for c in outside_candidates(s, 0.0, |_| true) {
        let Some(best) = role_for_margin(c.effective) else {
            continue;
        };
        let limits = limits_for(s, c.def, wage_scale(s, c.club), c.margin, best);
        let terms = opening_terms(&limits);
        push_offer(s, c.club, OfferKind::Contract, terms, limits, None, false);
    }
    // An academy that does not keep its player says so.
    let academy = club_competition(s, my_club)
        .map(|c| c.tier == 0 && c.pro_contracts)
        .unwrap_or(false);
    if academy && !current_offered && s.career.contract.is_none() {
        if let Some(d) = club_def(&my_name) {
            let margin = evaluation(s, d) - club_threshold(d);
            let key = if margin >= -4.0 {
                "journal.academy_extension"
            } else {
                s.career.set_flag("released");
                "journal.released"
            };
            journal(s, key, &[("club", my_name.clone())], 3);
        }
    }
}

/// Clubs above the current one bid for a player who stands out.
fn transfer_offers(s: &mut GameState, c: &PlayerContract) {
    if !makes_offers(s, s.club) || c.club != s.club {
        return;
    }
    let my_rep = club_def(&s.club_ref().name)
        .map(|d| d.reputation)
        .unwrap_or(0.0);
    let years_left = (c.end_season - s.date.season) as f32;
    for cand in outside_candidates(s, 2.0, |x| x.def.reputation > my_rep) {
        let Some(best) = role_for_margin(cand.effective) else {
            continue;
        };
        let eval = evaluation(s, cand.def);
        let fee = ((eval - 45.0).max(3.0).powi(2) * 1000.0 * (0.6 + 0.2 * years_left) / 10_000.0)
            .round() as u32
            * 10_000;
        let limits = limits_for(s, cand.def, wage_scale(s, cand.club), cand.margin, best);
        let terms = opening_terms(&limits);
        push_offer(
            s,
            cand.club,
            OfferKind::Transfer,
            terms,
            limits,
            Some(fee.max(10_000)),
            false,
        );
    }
}

/// A young player who hardly plays is offered a season-long loan one level below.
fn loan_offer(s: &mut GameState, c: &PlayerContract) {
    let season = s.date.season;
    let Some(div) = pyramid::division_of(s, s.club) else {
        return;
    };
    if s.protagonist().age > 21
        || c.club != s.club
        || c.end_season <= season + 1
        || !(1..=2).contains(&div.tier)
        || minutes_share(s) >= 0.25
    {
        return;
    }
    // The parent club keeps paying: the host, one or two levels below, only
    // needs a usable player. The highest level that wants him is chosen.
    let host = s
        .clubs
        .iter()
        .filter_map(|x| {
            let d = pyramid::division_of(s, x.id)?;
            if d.country != div.country {
                return None;
            }
            let tier = d.tier;
            let d = club_def(&x.name)?;
            (tier > div.tier).then(|| (x.id, tier, evaluation(s, d) - club_threshold(d)))
        })
        .filter(|(_, _, margin)| *margin >= -10.0)
        .min_by(|a, b| a.1.cmp(&b.1).then(b.2.total_cmp(&a.2)).then(a.0.cmp(&b.0)));
    let Some((host, _, margin)) = host else {
        return;
    };
    let d = club_def(&s.club_by_id(host).name).expect("data club");
    let limits = limits_for(s, d, 1.0, margin, SquadRole::Prospect);
    push_offer(
        s,
        host,
        OfferKind::Loan,
        c.terms.clone(),
        limits,
        None,
        false,
    );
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
    if o.offer.kind == OfferKind::Loan {
        return Err("a loan is not negotiable".into());
    }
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
    let kind = o.offer.kind;
    let (club, club_name) = (o.offer.club, o.offer.club_name.clone());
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
    if kind == OfferKind::Loan {
        s.career.loan = Some(Loan {
            parent: s.club,
            club,
            club_name: club_name.clone(),
            season: season + 1,
        });
        journal(s, "journal.loan_agreed", &[("club", club_name)], 2);
        return Ok(());
    }
    if let Some(old) = s.career.contract.take() {
        s.career.contract_history.push(old);
    }
    s.career.loan = None;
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
    if kind == OfferKind::Transfer {
        journal(
            s,
            "journal.transfer_agreed",
            &[("club", club_name.clone())],
            3,
        );
        crate::life::headline(s, "media.transfer", &[("club", club_name)], Tone::Positive);
    } else if s.career.contract_history.is_empty() {
        crate::life::headline(
            s,
            "media.first_contract",
            &[("club", club_name)],
            Tone::Positive,
        );
    }
    Ok(())
}

/// Start of a new season (ages already increased): unanswered offers expire,
/// loans start or end, a contract with another club moves the character, an
/// ended contract makes him a free agent, and at 18 a youth player moves up to
/// senior football. Competitions are rebuilt afterwards by the caller.
pub fn new_season(s: &mut GameState) {
    s.offers.clear();
    let season = s.date.season + 1;
    let age = s.protagonist().age;
    if age < pyramid::PYRAMID_AGE && s.career.contract.is_none() {
        return;
    }
    pyramid::ensure_clubs(s);
    let mut rng = Rng::stream(s.seed, "contract-move", &[season as u64]);
    let mut go = |s: &mut GameState, target: ClubId, key: &str| {
        if target == s.club {
            return;
        }
        transfer_protagonist(s, target, &mut rng);
        let name = s.club_ref().name.clone();
        journal(s, key, &[("club", name)], 3);
    };

    if let Some(l) = s.career.loan.clone() {
        if l.season == season {
            go(s, l.club, "journal.loan_start");
        } else if l.season < season {
            s.career.loan = None;
            if s.career.contract.as_ref().map(|c| c.club) == Some(l.parent) {
                go(s, l.parent, "journal.loan_end");
            }
        }
    }
    let mut floor_role = None;
    if let Some(c) = s.career.contract.clone() {
        if c.start_season == season {
            go(s, c.club, "journal.joined_club");
            floor_role = Some(c.terms.role);
        }
        if c.end_season < season {
            s.career.contract_history.push(c);
            s.career.contract = None;
            journal(s, "journal.contract_ended", &[], 2);
            if makes_offers(s, s.club) {
                if let Some(t) = amateur_landing(s) {
                    go(s, t, "journal.free_agent");
                }
            }
        }
    }
    if age >= 18 && club_competition(s, s.club).map(|c| c.tier) == Some(0) {
        let parent = club_def(&s.club_ref().name)
            .and_then(|d| d.parent.clone())
            .and_then(|k| club_id_by_key(s, &k));
        let academy = makes_offers(s, s.club);
        let contracted_here = s.career.contract.as_ref().map(|c| c.club) == Some(s.club);
        if contracted_here {
            if let Some(p) = parent {
                let name = s.club_by_id(p).name.clone();
                if let Some(c) = s.career.contract.as_mut() {
                    c.club = p;
                    c.club_name = name;
                    floor_role = Some(c.terms.role);
                }
                go(s, p, "journal.first_team");
            }
        } else if s.career.contract.is_none() {
            let target = if academy { None } else { parent }.or_else(|| amateur_landing(s));
            if let Some(t) = target {
                go(s, t, "journal.senior_football");
            }
        }
    }
    if let Some(role) = floor_role {
        let floor = [42.0, 55.0, 66.0][role.index()];
        let p = s.protagonist_mut();
        p.state.coach_confidence = p.state.coach_confidence.max(floor);
    }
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
        loan: s.career.loan.clone(),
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

//! Lot 13: a rival who follows the career, the press, sponsors and money.
//! Every headline, deal and euro comes from a simulated event or a rule
//! below; nothing here draws random numbers.

use crate::career::journal;
use crate::data::GameData;
use crate::state::GameState;
use fl_domain::contracts::Phase;
use fl_domain::employment::*;
use fl_domain::matchday::{MatchReport, Side};
use fl_domain::{ClubId, PlayerId};
use std::collections::BTreeMap;

pub const HEADLINE_LIMIT: usize = 40;
/// Yearly cost of each lifestyle (modest, comfortable, flashy), from 18.
pub const LIFESTYLE_COSTS: [u32; 3] = [6_000, 18_000, 45_000];
pub const ADULT_AGE: u8 = 18;

fn cost(l: Lifestyle) -> u32 {
    LIFESTYLE_COSTS[l as usize]
}

// ---------------------------------------------------------------------------
// Rival
// ---------------------------------------------------------------------------

/// Picks the rival when the career starts: the best player of the same
/// generation and the same side of the pitch in another club of the league.
pub fn choose_rival(s: &mut GameState) {
    let me = s.protagonist().clone();
    let rival = s
        .competition
        .clubs
        .iter()
        .filter(|c| **c != s.club)
        .flat_map(|c| s.club_by_id(*c).squad.iter())
        .filter_map(|id| s.players.get(id))
        .filter(|p| {
            p.age.abs_diff(me.age) <= 1 && p.position.is_attacker() == me.position.is_attacker()
        })
        .max_by(|a, b| a.overall().total_cmp(&b.overall()).then(b.id.cmp(&a.id)))
        .map(|p| p.id);
    let Some(rival) = rival else {
        return;
    };
    s.career.rivalry = Some(Rivalry {
        rival,
        since_season: s.date.season,
        meetings: 0,
        wins: 0,
        draws: 0,
        losses: 0,
        my_goals: 0,
        rival_goals: 0,
    });
    s.career
        .relationships
        .entry(rival)
        .or_insert(fl_domain::career::Relationship {
            affinity: -10.0,
            trust: 0.0,
            memories: vec![],
        });
    s.career.set_flag("has_rival");
}

/// Start of a season: if the rival's club no longer plays in the character's
/// competition, the rival moves to the club of that competition that best
/// matches his level, so that the rivalry goes on.
pub fn place_rival(s: &mut GameState) {
    let Some(r) = s.career.rivalry.clone() else {
        return;
    };
    let Some(rival) = s.players.get(&r.rival).cloned() else {
        return;
    };
    if rival.retired {
        return;
    }
    let current = rival.club;
    if current.map(|c| s.competition.clubs.contains(&c)) == Some(true) {
        return;
    }
    let level = |c: ClubId| {
        let sq = &s.club_by_id(c).squad;
        sq.iter()
            .filter_map(|id| s.players.get(id))
            .map(|p| p.overall())
            .sum::<f32>()
            / sq.len().max(1) as f32
    };
    let target = s
        .competition
        .clubs
        .iter()
        .copied()
        .filter(|c| *c != s.club)
        .min_by(|a, b| {
            (level(*a) - rival.overall())
                .abs()
                .total_cmp(&(level(*b) - rival.overall()).abs())
                .then(a.cmp(b))
        });
    let Some(target) = target else {
        return;
    };
    if let Some(old) = current {
        if let Some(c) = s.clubs.iter_mut().find(|c| c.id == old) {
            c.squad.retain(|x| *x != r.rival);
        }
    }
    let used: Vec<u8> = s
        .club_by_id(target)
        .squad
        .iter()
        .filter_map(|id| s.players.get(id).map(|p| p.shirt_number))
        .collect();
    let shirt = (1..=99u8).find(|n| !used.contains(n)).unwrap_or(99);
    s.club_by_id_mut(target).squad.push(r.rival);
    if let Some(p) = s.players.get_mut(&r.rival) {
        p.club = Some(target);
        p.shirt_number = shirt;
    }
    let club = s.club_by_id(target).name.clone();
    journal(
        s,
        "journal.rival_moved",
        &[("rival", rival.full_name()), ("club", club)],
        1,
    );
}

/// Head-to-head record when the character and his rival faced each other.
fn record_meeting(s: &mut GameState, r: &MatchReport, my_side: Side) {
    let Some(mut rv) = s.career.rivalry.clone() else {
        return;
    };
    let me = s.career.player;
    let mine = r.lines.iter().find(|l| l.player == me);
    let his = r
        .lines
        .iter()
        .find(|l| l.player == rv.rival && l.side != Some(my_side));
    let (Some(mine), Some(his)) = (mine, his) else {
        return;
    };
    let (gf, ga) = match my_side {
        Side::Home => (r.home_goals, r.away_goals),
        Side::Away => (r.away_goals, r.home_goals),
    };
    rv.meetings += 1;
    match gf.cmp(&ga) {
        std::cmp::Ordering::Greater => rv.wins += 1,
        std::cmp::Ordering::Equal => rv.draws += 1,
        std::cmp::Ordering::Less => rv.losses += 1,
    }
    rv.my_goals += mine.goals as u16;
    rv.rival_goals += his.goals as u16;
    let name = s
        .players
        .get(&rv.rival)
        .map(|p| p.full_name())
        .unwrap_or_default();
    s.career.rivalry = Some(rv);
    s.career.set_flag("rival_met");
    if mine.goals > 0 && gf > ga {
        headline(s, "media.beat_rival", &[("rival", name)], Tone::Positive);
    } else if his.goals > 0 && gf < ga {
        headline(s, "media.rival_wins", &[("rival", name)], Tone::Negative);
    }
}

// ---------------------------------------------------------------------------
// Media
// ---------------------------------------------------------------------------

/// How closely the press follows the character (0..100).
pub fn media_attention(s: &GameState) -> f32 {
    let p = s.protagonist();
    let mut a = p.state.reputation_local * 0.6;
    a += match crate::pyramid::division_of(s, s.club).map(|d| d.tier) {
        Some(1) => 20.0,
        Some(2) => 10.0,
        Some(_) => 3.0,
        None => {
            if crate::employment::club_competition(s, s.club)
                .map(|c| c.pro_contracts)
                .unwrap_or(false)
            {
                5.0
            } else {
                0.0
            }
        }
    };
    a += s.career.international_totals.appearances.min(10) as f32 * 2.0;
    a += s.career.youth_international_totals.appearances.min(5) as f32;
    if s.career.finances.lifestyle == Lifestyle::Flashy {
        a += 8.0;
    }
    a.clamp(0.0, 100.0)
}

pub fn headline(s: &mut GameState, key: &str, params: &[(&str, String)], tone: Tone) {
    s.career.headlines.push(Headline {
        season: s.date.season,
        week: s.date.week,
        key: key.to_string(),
        params: params
            .iter()
            .map(|(k, v)| (k.to_string(), v.clone()))
            .collect::<BTreeMap<_, _>>(),
        tone,
    });
    let n = s.career.headlines.len();
    if n > HEADLINE_LIMIT {
        s.career.headlines.drain(0..n - HEADLINE_LIMIT);
    }
}

fn negative_this_season(s: &GameState) -> usize {
    s.career
        .headlines
        .iter()
        .filter(|h| h.season == s.date.season && h.tone == Tone::Negative)
        .count()
}

/// After a club match of the character: rival record and at most one headline.
pub fn after_match(s: &mut GameState, r: &MatchReport, my_side: Side, opponent: &str) {
    record_meeting(s, r, my_side);
    let me = s.career.player;
    let attention = media_attention(s);
    let opp = ("opponent", opponent.to_string());
    match r.lines.iter().find(|l| l.player == me) {
        Some(l) if l.goals >= 3 => headline(s, "media.hat_trick", &[opp], Tone::Positive),
        Some(l) if l.rating >= 8.0 => headline(s, "media.star_performance", &[opp], Tone::Positive),
        Some(l) if l.goals == 2 && attention >= 15.0 => {
            headline(s, "media.brace", &[opp], Tone::Positive)
        }
        Some(l) if l.rating <= 5.3 && attention >= 25.0 => {
            headline(s, "media.poor_display", &[opp], Tone::Negative)
        }
        None if attention >= 40.0 && s.career.benched_streak == 3 => {
            headline(s, "media.benched", &[], Tone::Negative)
        }
        _ => {}
    }
}

// ---------------------------------------------------------------------------
// Season review: sponsors and money
// ---------------------------------------------------------------------------

fn active_deals(s: &GameState, season: u16) -> Vec<SponsorDeal> {
    s.career
        .sponsors
        .iter()
        .filter(|d| d.start_season <= season && season <= d.end_season)
        .cloned()
        .collect()
}

fn team_matches_played(s: &GameState) -> u32 {
    s.competition
        .fixtures
        .iter()
        .filter(|f| f.result.is_some() && (f.home == s.club || f.away == s.club))
        .count() as u32
}

pub fn season_end(s: &mut GameState) {
    let season = s.date.season;
    let data = GameData::embedded();
    // Season verdict of the press.
    let p = s.protagonist().clone();
    let attention = media_attention(s);
    if p.season.appearances >= 4 && p.season.avg_rating() >= 7.0 {
        headline(s, "media.season_praise", &[], Tone::Positive);
    } else if p.season.appearances >= 4 && p.season.avg_rating() < 6.0 && attention >= 30.0 {
        headline(s, "media.season_criticism", &[], Tone::Negative);
    }
    // Sponsor clauses.
    let negative = negative_this_season(s);
    let share = p.season.appearances as f32 / team_matches_played(s).max(1) as f32;
    let mut kept = Vec::new();
    for d in std::mem::take(&mut s.career.sponsors) {
        let running = d.start_season <= season && season <= d.end_season;
        let broken = running
            && match d.clause {
                SponsorClause::Image => negative >= 3,
                SponsorClause::Performance => share < 0.3,
            };
        if broken {
            journal(
                s,
                "journal.sponsor_lost",
                &[("brand", d.brand_name.clone())],
                2,
            );
            headline(
                s,
                "media.sponsor_lost",
                &[("brand", d.brand_name.clone())],
                Tone::Negative,
            );
        } else {
            kept.push(d);
        }
    }
    s.career.sponsors = kept;
    // Money of the season.
    let mut income: i64 = active_deals(s, season)
        .iter()
        .map(|d| d.yearly_amount as i64)
        .sum();
    if let Some(c) = &s.career.contract {
        if c.start_season <= season {
            let fee = crate::employment::agent_def(s)
                .map(|a| a.fee_percent)
                .unwrap_or(0) as i64;
            income += c.terms.monthly_wage as i64 * 12 * (100 - fee) / 100;
        }
    }
    let expenses: i64 = if p.age >= ADULT_AGE {
        cost(s.career.finances.lifestyle) as i64
    } else {
        0
    };
    let f = &mut s.career.finances;
    f.savings += income - expenses;
    f.last_income = income;
    f.last_expenses = expenses;
    if f.savings < 0 && f.lifestyle != Lifestyle::Modest {
        f.lifestyle = Lifestyle::Modest;
        journal(s, "journal.money_trouble", &[], 2);
    }
    // Ended deals leave the list.
    s.career.sponsors.retain(|d| d.end_season > season);
    // New offers.
    s.career.sponsor_offers.clear();
    if p.age < 16 {
        return;
    }
    let active = s.career.sponsors.len();
    let room = (data.sponsors.max_active as usize)
        .saturating_sub(active)
        .min(2);
    let attention = media_attention(s);
    let mut brands: Vec<_> = data
        .sponsors
        .brands
        .iter()
        .filter(|b| b.min_attention <= attention)
        .filter(|b| !s.career.sponsors.iter().any(|d| d.brand == b.id))
        .collect();
    brands.sort_by(|a, b| b.base_yearly.cmp(&a.base_yearly).then(a.id.cmp(&b.id)));
    for (i, b) in brands.into_iter().take(room).enumerate() {
        let amount =
            ((b.base_yearly as f32 * (0.6 + attention / 100.0)) / 100.0).round() as u32 * 100;
        s.career.sponsor_offers.push(SponsorOffer {
            id: i as u32 + 1,
            deal: SponsorDeal {
                brand: b.id.clone(),
                brand_name: b.name.clone(),
                yearly_amount: amount,
                clause: b.clause,
                start_season: season + 1,
                end_season: season + 2,
            },
            status: OfferStatus::Open,
        });
    }
    if !s.career.sponsor_offers.is_empty() {
        journal(
            s,
            "journal.sponsor_offers",
            &[("count", s.career.sponsor_offers.len().to_string())],
            1,
        );
    }
}

pub fn new_season(s: &mut GameState) {
    s.career.sponsor_offers.clear();
    s.career.clear_flag("rival_met");
}

pub fn answer_sponsor(s: &mut GameState, id: u32, accept: bool) -> Result<(), String> {
    if s.phase != Phase::SeasonEnd {
        return Err("sponsor offers are handled in the season review".into());
    }
    let max = GameData::embedded().sponsors.max_active as usize;
    let active = s.career.sponsors.len();
    let o = s
        .career
        .sponsor_offers
        .iter_mut()
        .find(|o| o.id == id)
        .ok_or("unknown sponsor offer")?;
    if o.status != OfferStatus::Open {
        return Err("this offer is closed".into());
    }
    if !accept {
        o.status = OfferStatus::Rejected;
        return Ok(());
    }
    if active >= max {
        return Err("too many sponsors already".into());
    }
    o.status = OfferStatus::Signed;
    let deal = o.deal.clone();
    s.career.sponsors.push(deal.clone());
    journal(
        s,
        "journal.sponsor_signed",
        &[("brand", deal.brand_name.clone())],
        2,
    );
    headline(
        s,
        "media.sponsor_signed",
        &[("brand", deal.brand_name)],
        Tone::Positive,
    );
    Ok(())
}

// ---------------------------------------------------------------------------
// Lifestyle
// ---------------------------------------------------------------------------

pub fn allowed_lifestyles(s: &GameState) -> Vec<Lifestyle> {
    if s.protagonist().age < ADULT_AGE {
        return vec![Lifestyle::Modest];
    }
    let f = &s.career.finances;
    let can = |l: Lifestyle| f.savings >= cost(l) as i64 || f.last_income >= cost(l) as i64;
    [Lifestyle::Modest, Lifestyle::Comfortable, Lifestyle::Flashy]
        .into_iter()
        .filter(|l| *l == Lifestyle::Modest || can(*l))
        .collect()
}

pub fn set_lifestyle(s: &mut GameState, l: Lifestyle) -> Result<(), String> {
    if s.phase != Phase::Week {
        return Err("the lifestyle changes from the weekly hub".into());
    }
    if !allowed_lifestyles(s).contains(&l) {
        return Err("this lifestyle is not affordable".into());
    }
    s.career.finances.lifestyle = l;
    Ok(())
}

/// Weekly effect of the lifestyle (adults only).
pub fn weekly(s: &mut GameState) {
    if s.protagonist().age < ADULT_AGE {
        return;
    }
    let l = s.career.finances.lifestyle;
    let pace = crate::calendar::season_pace(s.competition.weeks_in_season);
    let st = &mut s.protagonist_mut().state;
    match l {
        Lifestyle::Modest => {}
        Lifestyle::Comfortable => st.morale = (st.morale + 0.3 * pace).min(100.0),
        Lifestyle::Flashy => {
            st.morale = (st.morale + 0.8 * pace).min(100.0);
            // Late nights.
            st.fatigue = (st.fatigue + pace).min(100.0);
        }
    }
}

// ---------------------------------------------------------------------------
// View
// ---------------------------------------------------------------------------

fn rival_view(s: &GameState) -> Option<RivalView> {
    let r = s.career.rivalry.clone()?;
    let p = s.players.get(&r.rival)?;
    let club = p.club.and_then(|c| s.clubs.iter().find(|x| x.id == c));
    Some(RivalView {
        name: p.full_name(),
        age: p.age,
        club_name: club.map(|c| c.name.clone()).unwrap_or_default(),
        club_color: club.map(|c| c.primary_color.clone()).unwrap_or_default(),
        overall: p.overall().round(),
        season_goals: p.season.goals,
        season_appearances: p.season.appearances,
        season_rating: p.season.avg_rating(),
        affinity: s
            .career
            .relationships
            .get(&r.rival)
            .map(|x| x.affinity)
            .unwrap_or(0.0),
        rivalry: r,
    })
}

pub fn view(s: &GameState) -> LifeView {
    let mut headlines = s.career.headlines.clone();
    headlines.reverse();
    LifeView {
        rival: rival_view(s),
        media_attention: media_attention(s).round(),
        headlines,
        sponsors: s.career.sponsors.clone(),
        sponsor_offers: s.career.sponsor_offers.clone(),
        finances: s.career.finances.clone(),
        lifestyle_costs: LIFESTYLE_COSTS.to_vec(),
        lifestyle_allowed: allowed_lifestyles(s),
    }
}

/// The rival, for narrative bindings.
pub fn rival_id(s: &GameState) -> Option<PlayerId> {
    let r = s.career.rivalry.as_ref()?;
    s.players.get(&r.rival).filter(|p| !p.retired).map(|p| p.id)
}

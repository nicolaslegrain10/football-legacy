//! National teams (lot 12): call-ups, the yearly international window played
//! like a club match (detailed level), and international tournaments played
//! at the end of the season (statistical level). Nations and tournaments are
//! fictional data (`game-data/international/nations.json`); national squads
//! are generated fictional players, renewed every season.

use crate::career::journal;
use crate::data::{GameData, NationDef, TournamentDef};
use crate::match_engine::MatchSession;
use crate::rng::{fnv1a, Rng};
use crate::state::GameState;
use crate::worldgen::{gen_player, SQUAD_TEMPLATE};
use fl_domain::contracts::Phase;
use fl_domain::employment::*;
use fl_domain::matchday::MatchReport;
use fl_domain::player::SeasonStats;
use fl_domain::world::{Club, Coach, Fixture};
use fl_domain::{ClubId, FixtureId};
use serde::{Deserialize, Serialize};

/// Points below the national squad's level at which a player is still picked.
pub const SELECTION_MARGIN: f32 = 3.5;

/// International fixtures never collide with league fixtures.
pub const FIXTURE_BASE: FixtureId = 3_000_000;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NationalTeam {
    pub code: String,
    pub category: NationalCategory,
    pub club: ClubId,
    /// Season the squad was picked for.
    pub season: u16,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct InternationalState {
    pub teams: Vec<NationalTeam>,
    /// National team the character plays for in the current window match.
    pub current: Option<ClubId>,
}

fn nation(code: &str) -> Option<&'static NationDef> {
    GameData::embedded()
        .international
        .nations
        .iter()
        .find(|n| n.code == code)
}

pub fn window_week() -> u8 {
    GameData::embedded().international.window_week
}

pub fn category_for_age(age: u8) -> Option<NationalCategory> {
    match age {
        15..=17 => Some(NationalCategory::U17),
        18.. => Some(NationalCategory::Senior),
        _ => None,
    }
}

fn level(n: &NationDef, cat: NationalCategory) -> f32 {
    match cat {
        NationalCategory::U17 => n.youth_strength,
        NationalCategory::Senior => n.strength,
    }
}

/// How the national coach rates the character (deterministic).
pub fn selection_value(s: &GameState, cat: NationalCategory) -> f32 {
    let p = s.protagonist();
    let mut v = p.overall() + (p.state.form - 50.0) * 0.08;
    match cat {
        NationalCategory::U17 => {
            // Academy players are followed closely by the federation.
            if crate::employment::club_competition(s, s.club)
                .map(|c| c.pro_contracts)
                .unwrap_or(false)
            {
                v += 2.0;
            }
        }
        NationalCategory::Senior => {
            v += match crate::pyramid::division_of(s, s.club).map(|d| d.tier) {
                Some(1) => 2.0,
                Some(2) => 0.0,
                Some(_) => -3.0,
                None => -5.0,
            };
            if crate::employment::minutes_share(s) < 0.3 {
                v -= 3.0;
            }
        }
    }
    v
}

/// Nation and category the character would be called up for today, if any.
pub fn call_up(s: &GameState) -> Option<(&'static NationDef, NationalCategory)> {
    let p = s.protagonist();
    let n = nation(&p.nationality)?;
    let cat = category_for_age(p.age)?;
    if p.state.injury_weeks > 0 {
        return None;
    }
    (selection_value(s, cat) >= level(n, cat) - SELECTION_MARGIN).then_some((n, cat))
}

/// The club entry of a national team, with a squad picked for this season.
pub fn ensure_team(s: &mut GameState, code: &str, cat: NationalCategory) -> Option<ClubId> {
    let n = nation(code)?;
    let season = s.date.season;
    if let Some(t) = s
        .international
        .teams
        .iter()
        .find(|t| t.code == code && t.category == cat)
    {
        if t.season == season {
            return Some(t.club);
        }
    }
    let data = GameData::embedded();
    let mut rng = Rng::stream(
        s.seed,
        "national-team",
        &[season as u64, fnv1a(code.as_bytes()), cat as u64],
    );
    let existing = s
        .international
        .teams
        .iter()
        .position(|t| t.code == code && t.category == cat);
    let club = match existing {
        Some(i) => {
            let id = s.international.teams[i].club;
            // Last season's squad leaves the save unless the character knows them.
            let old = std::mem::take(&mut s.club_by_id_mut(id).squad);
            for pid in old {
                if pid != s.career.player && !s.career.relationships.contains_key(&pid) {
                    s.players.remove(&pid);
                }
            }
            s.international.teams[i].season = season;
            id
        }
        None => {
            let id = s.clubs.iter().map(|c| c.id).max().unwrap_or(0) + 1;
            let suffix = match cat {
                NationalCategory::U17 => " U17",
                NationalCategory::Senior => "",
            };
            s.clubs.push(Club {
                id,
                name: format!("{}{suffix}", n.name),
                short_name: format!("{}{suffix}", n.short_name),
                city: n.name.clone(),
                primary_color: n.primary_color.clone(),
                secondary_color: n.secondary_color.clone(),
                reputation: 90.0,
                facilities: 90.0,
                coach: Coach {
                    name: n.coach.name.clone(),
                    philosophy: n.coach.philosophy,
                    formation: n.coach.formation,
                    quality: n.coach.quality,
                    youth_trust: n.coach.youth_trust,
                },
                squad: vec![],
            });
            s.international.teams.push(NationalTeam {
                code: code.to_string(),
                category: cat,
                club: id,
                season,
            });
            id
        }
    };
    let mut squad = Vec::new();
    let mut shirt = 1u8;
    for (pos, count) in SQUAD_TEMPLATE {
        for _ in 0..*count {
            let pid = s.next_player_id;
            s.next_player_id += 1;
            let age = match cat {
                NationalCategory::U17 => rng.range_u32(15, 17) as u8,
                NationalCategory::Senior => rng.range_u32(21, 32) as u8,
            };
            let mut p = gen_player(
                &mut rng,
                data,
                pid,
                *pos,
                level(n, cat),
                age,
                Some(club),
                shirt,
                code,
            );
            p.nationality = code.to_string();
            s.players.insert(pid, p);
            squad.push(pid);
            shirt += 1;
        }
    }
    s.club_by_id_mut(club).squad = squad;
    Some(club)
}

fn half_length(cat: NationalCategory) -> u8 {
    match cat {
        NationalCategory::U17 => 40,
        NationalCategory::Senior => 45,
    }
}

/// International window: if the character is called up, his national team
/// plays a friendly and the pre-match screen opens. Returns true if so.
pub fn open_window(s: &mut GameState) -> bool {
    if s.date.week != window_week() {
        return false;
    }
    let Some((n, cat)) = call_up(s) else {
        return false;
    };
    let me = s.career.player;
    let season = s.date.season;
    let Some(team) = ensure_team(s, &n.code, cat) else {
        return false;
    };
    let mut rng = Rng::stream(s.seed, "intl-opponent", &[season as u64]);
    let others: Vec<&NationDef> = GameData::embedded()
        .international
        .nations
        .iter()
        .filter(|x| x.code != n.code)
        .collect();
    let Some(opp) = rng.pick(&others).copied() else {
        return false;
    };
    let Some(opp_team) = ensure_team(s, &opp.code, cat) else {
        return false;
    };
    let first_cap = match cat {
        NationalCategory::U17 => s.career.youth_international_totals.appearances == 0,
        NationalCategory::Senior => s.career.international_totals.appearances == 0,
    } && !s.career.journal.iter().any(|j| j.key == call_up_key(cat));
    s.club_by_id_mut(team).squad.push(me);
    if first_cap {
        let name = s.club_by_id(team).name.clone();
        journal(s, call_up_key(cat), &[("team", name.clone())], 3);
        crate::life::headline(s, "media.call_up", &[("team", name)], Tone::Positive);
    }
    let (home, away) = if season.is_multiple_of(2) {
        (team, opp_team)
    } else {
        (opp_team, team)
    };
    let fixture = Fixture {
        id: FIXTURE_BASE + season as FixtureId * 10,
        week: s.date.week,
        home,
        away,
        result: None,
    };
    let home_club = s.club_by_id(home).clone();
    let away_club = s.club_by_id(away).clone();
    let mut session = MatchSession::new(
        s.seed,
        &fixture,
        &home_club,
        &away_club,
        &s.players,
        Some(me),
        &s.career.settings,
        half_length(cat),
    );
    session.lineup.coach_reason_key = if session.lineup.protagonist_starts {
        "lineup.reason.national_starter"
    } else {
        "lineup.reason.national_bench"
    }
    .to_string();
    s.lineup = Some(session.lineup.clone());
    s.session = Some(session);
    s.international.current = Some(team);
    s.phase = Phase::PreMatch;
    true
}

fn call_up_key(cat: NationalCategory) -> &'static str {
    match cat {
        NationalCategory::U17 => "journal.first_call_up.u17",
        NationalCategory::Senior => "journal.first_call_up.senior",
    }
}

fn add_line(t: &mut SeasonStats, l: &fl_domain::matchday::PlayerLine, motm: bool) {
    t.appearances += 1;
    if l.started {
        t.starts += 1;
    }
    t.minutes += l.minutes as u32;
    t.goals += l.goals as u32;
    t.assists += l.assists as u32;
    t.shots += l.shots as u32;
    t.shots_on_target += l.shots_on_target as u32;
    t.rating_sum += l.rating;
    t.tackles += l.tackles as u32;
    t.interceptions += l.interceptions as u32;
    t.saves += l.saves as u32;
    if motm {
        t.motm += 1;
    }
}

fn team_category(s: &GameState, team: ClubId) -> NationalCategory {
    s.international
        .teams
        .iter()
        .find(|t| t.club == team)
        .map(|t| t.category)
        .unwrap_or(NationalCategory::Senior)
}

/// Consequences of a window match: international totals only (club statistics
/// are untouched), confidence, reputation and experience for the character.
pub fn apply_window_report(s: &mut GameState, r: &MatchReport) {
    let Some(team) = s.international.current else {
        return;
    };
    let cat = team_category(s, team);
    let me = s.career.player;
    let Some(line) = r.lines.iter().find(|l| l.player == me).cloned() else {
        return;
    };
    let motm = r.man_of_the_match == Some(me);
    let before = match cat {
        NationalCategory::U17 => s.career.youth_international_totals.goals,
        NationalCategory::Senior => s.career.international_totals.goals,
    };
    let caps_before = s.career.international_totals.appearances;
    match cat {
        NationalCategory::U17 => add_line(&mut s.career.youth_international_totals, &line, motm),
        NationalCategory::Senior => add_line(&mut s.career.international_totals, &line, motm),
    }
    if cat == NationalCategory::Senior {
        let caps_after = s.career.international_totals.appearances;
        crate::career_table::cap_milestones(s, caps_before, caps_after);
    }
    let total = r.lines.iter().map(|l| l.minutes).max().unwrap_or(90);
    // One match a year, whatever the length of the league season: full weight.
    let pace = 1.0;
    {
        let p = s.protagonist_mut();
        let st = &mut p.state;
        st.confidence = (st.confidence + 3.0 + (line.rating - 6.3) * 4.0).clamp(0.0, 100.0);
        st.morale = (st.morale + 4.0 + line.goals as f32 * 4.0).clamp(0.0, 100.0);
        st.reputation_local = (st.reputation_local + 2.0 + line.goals as f32 * 2.0).min(100.0);
        st.fatigue = (st.fatigue + line.minutes as f32 / 3.2).min(100.0);
        crate::training::match_experience(p, line.minutes, total, line.rating, None, pace);
    }
    s.career.scout_interest = (s.career.scout_interest + 3.0).min(100.0);
    if line.goals > 0 && before == 0 {
        let key = match cat {
            NationalCategory::U17 => "journal.first_international_goal.u17",
            NationalCategory::Senior => "journal.first_international_goal.senior",
        };
        let name = s.club_by_id(team).name.clone();
        journal(s, key, &[("team", name)], 3);
    }
}

/// End of the window match: the character goes back to his club.
pub fn close_window(s: &mut GameState) {
    if let Some(team) = s.international.current.take() {
        let me = s.career.player;
        s.club_by_id_mut(team).squad.retain(|x| *x != me);
    }
}

/// Start of a season: national teams of an age group the character has left
/// are removed from the world (their players too, unless he knows them).
pub fn prune(s: &mut GameState) {
    let keep = category_for_age(s.protagonist().age);
    let me = s.career.player;
    let (gone, kept): (Vec<NationalTeam>, Vec<NationalTeam>) =
        std::mem::take(&mut s.international.teams)
            .into_iter()
            .partition(|t| Some(t.category) != keep);
    s.international.teams = kept;
    for t in gone {
        if let Some(i) = s.clubs.iter().position(|c| c.id == t.club) {
            let club = s.clubs.remove(i);
            for pid in club.squad {
                if pid != me && !s.career.relationships.contains_key(&pid) {
                    s.players.remove(&pid);
                }
            }
        }
    }
}

fn plays_this_season(t: &TournamentDef, season: u16) -> bool {
    season % t.every == t.offset % t.every
}

/// End of season: international tournaments of the year, at the statistical
/// level. The character plays if he is called up and his nation qualified.
pub fn season_tournaments(s: &mut GameState) {
    let data = GameData::embedded();
    let season = s.date.season;
    let me = s.career.player;
    let my_call = call_up(s).map(|(n, c)| (n.code.clone(), c));
    let my_nation = s.protagonist().nationality.clone();
    let my_category = category_for_age(s.protagonist().age);
    for (ti, t) in data.international.tournaments.iter().enumerate() {
        // Only the tournaments of the character's age group are followed.
        if !plays_this_season(t, season) || my_category != Some(t.category) {
            continue;
        }
        let mut teams: Vec<(String, ClubId)> = Vec::new();
        for code in &t.nations {
            if let Some(id) = ensure_team(s, code, t.category) {
                teams.push((code.clone(), id));
            }
        }
        let called = my_call
            .as_ref()
            .map(|(c, cat)| *cat == t.category && t.nations.contains(c))
            .unwrap_or(false);
        let my_team = teams.iter().find(|(c, _)| *c == my_nation).map(|x| x.1);
        if called {
            if let Some(team) = my_team {
                s.club_by_id_mut(team).squad.push(me);
            }
        }
        let mut rng = Rng::stream(s.seed, "tournament", &[season as u64, ti as u64]);
        // Bracket: 1-8, 2-7, 3-6, 4-5, then winners in order.
        let mut alive: Vec<(String, ClubId)> = vec![
            teams[0].clone(),
            teams[7].clone(),
            teams[3].clone(),
            teams[4].clone(),
            teams[1].clone(),
            teams[6].clone(),
            teams[2].clone(),
            teams[5].clone(),
        ];
        let mut stage: Option<TournamentStage> = None;
        let (mut goals, mut apps) = (0u8, 0u8);
        let mut stats = SeasonStats::default();
        let mut match_no = 0u32;
        for round in [
            TournamentStage::QuarterFinal,
            TournamentStage::SemiFinal,
            TournamentStage::Final,
        ] {
            let mut next = Vec::new();
            for pair in alive.chunks(2) {
                let (a, b) = (&pair[0], &pair[1]);
                let f = Fixture {
                    id: FIXTURE_BASE
                        + 500_000
                        + season as FixtureId * 100
                        + ti as FixtureId * 10
                        + match_no,
                    week: s.competition.weeks_in_season,
                    home: a.1,
                    away: b.1,
                    result: None,
                };
                match_no += 1;
                let home = s.club_by_id(a.1).clone();
                let away = s.club_by_id(b.1).clone();
                let r = crate::quick_match::simulate(
                    s.seed,
                    &f,
                    &home,
                    &away,
                    &s.players,
                    half_length(t.category),
                );
                // A draw goes to a shoot-out.
                let home_wins = match r.home_goals.cmp(&r.away_goals) {
                    std::cmp::Ordering::Greater => true,
                    std::cmp::Ordering::Less => false,
                    std::cmp::Ordering::Equal => rng.chance(0.5),
                };
                if let Some(l) = r.lines.iter().find(|l| l.player == me) {
                    goals += l.goals;
                    apps += 1;
                    add_line(&mut stats, l, r.man_of_the_match == Some(me));
                }
                let (winner, loser) = if home_wins { (a, b) } else { (b, a) };
                if loser.0 == my_nation {
                    stage = Some(round);
                }
                next.push(winner.clone());
            }
            alive = next;
        }
        let champion = alive[0].clone();
        if champion.0 == my_nation {
            stage = Some(TournamentStage::Winner);
        }
        if called {
            if let Some(team) = my_team {
                s.club_by_id_mut(team).squad.retain(|x| *x != me);
            }
            let caps_before = s.career.international_totals.appearances;
            let totals = match t.category {
                NationalCategory::U17 => &mut s.career.youth_international_totals,
                NationalCategory::Senior => &mut s.career.international_totals,
            };
            merge(totals, &stats);
            if t.category == NationalCategory::Senior {
                let caps_after = s.career.international_totals.appearances;
                crate::career_table::cap_milestones(s, caps_before, caps_after);
            }
        }
        let nation_played = t.nations.contains(&my_nation);
        let winner_name = nation(&champion.0)
            .map(|n| n.name.clone())
            .unwrap_or_default();
        s.career.tournaments.push(TournamentRecord {
            season,
            tournament: t.id.clone(),
            name_key: t.name_key.clone(),
            category: t.category,
            winner: champion.0.clone(),
            winner_name: winner_name.clone(),
            nation_played,
            called_up: called,
            stage,
            goals,
            appearances: apps,
        });
        if called {
            let key = match stage {
                Some(TournamentStage::Winner) => "won",
                Some(TournamentStage::Final) => "final",
                Some(TournamentStage::SemiFinal) => "semi_final",
                _ => "quarter_final",
            };
            journal(
                s,
                &format!("journal.{}.{key}", t.id),
                &[("goals", goals.to_string())],
                if key == "won" { 3 } else { 2 },
            );
            if key == "won" {
                crate::legacy::honour(
                    s,
                    season,
                    "honour.tournament",
                    &[("tournament_key", t.name_key.clone())],
                );
                crate::life::headline(s, &format!("media.{}.won", t.id), &[], Tone::Positive);
            }
        }
    }
}

fn merge(t: &mut SeasonStats, x: &SeasonStats) {
    t.appearances += x.appearances;
    t.starts += x.starts;
    t.minutes += x.minutes;
    t.goals += x.goals;
    t.assists += x.assists;
    t.shots += x.shots;
    t.shots_on_target += x.shots_on_target;
    t.rating_sum += x.rating_sum;
    t.tackles += x.tackles;
    t.interceptions += x.interceptions;
    t.saves += x.saves;
    t.motm += x.motm;
}

pub fn view(s: &GameState) -> InternationalView {
    let p = s.protagonist();
    let n = nation(&p.nationality);
    InternationalView {
        nation: n.map(|n| n.code.clone()),
        nation_name: n.map(|n| n.name.clone()),
        category: category_for_age(p.age).unwrap_or(NationalCategory::U17),
        window_week: window_week(),
        in_contention: call_up(s).is_some(),
        totals: s.career.international_totals.clone(),
        youth_totals: s.career.youth_international_totals.clone(),
        history: s.career.tournaments.clone(),
    }
}

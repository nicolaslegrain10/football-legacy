//! Career flow: weeks, matches, consequences, season end.

use crate::calendar;
use crate::data::GameData;
use crate::match_engine::MatchSession;
use crate::rng::Rng;
use crate::state::GameState;
use crate::training;
use fl_domain::career::{JournalEntry, SeasonRecord, Settings};
use fl_domain::contracts::{AdvanceTarget, Award, Objective, Phase, SeasonSummary, SquadStatus};
use fl_domain::matchday::{MatchReport, Side};
use fl_domain::player::{Position, SeasonStats};
use fl_domain::world::{Fixture, FixtureResult};
use std::collections::BTreeMap;

pub fn journal(s: &mut GameState, key: &str, params: &[(&str, String)], importance: u8) {
    let age = s.protagonist().age;
    s.career.journal.push(JournalEntry {
        season: s.date.season,
        week: s.date.week,
        age,
        key: key.to_string(),
        params: params
            .iter()
            .map(|(k, v)| (k.to_string(), v.clone()))
            .collect::<BTreeMap<_, _>>(),
        importance,
    });
}

pub fn my_fixture_this_week(s: &GameState) -> Option<Fixture> {
    s.competition
        .fixtures
        .iter()
        .find(|f| {
            f.week == s.date.week && f.result.is_none() && (f.home == s.club || f.away == s.club)
        })
        .cloned()
}

pub fn next_fixture(s: &GameState) -> Option<Fixture> {
    s.competition
        .fixtures
        .iter()
        .filter(|f| f.result.is_none() && (f.home == s.club || f.away == s.club))
        .min_by_key(|f| (f.week, f.id))
        .cloned()
}

/// Weekly hub → train, then either pre-match or end of week.
pub fn advance_week(s: &mut GameState) -> Result<(), String> {
    if s.phase != Phase::Week {
        return Err("advance_week only from the weekly hub".into());
    }
    if s.narrative.active.is_some() {
        return Err("resolve the pending event first".into());
    }
    s.narrative.last_outcome = None;
    let report = training::apply_week(s);
    s.last_training = Some(report);
    training::npc_week(s);

    if let Some(f) = my_fixture_this_week(s) {
        let home = s.club_by_id(f.home).clone();
        let away = s.club_by_id(f.away).clone();
        let mut session = MatchSession::new(
            s.seed,
            &f,
            &home,
            &away,
            &s.players,
            Some(s.career.player),
            &s.career.settings,
            s.competition.half_length_minutes,
        );
        let me = s.protagonist();
        session.lineup.coach_reason_key = if session.lineup.protagonist_starts {
            "lineup.reason.starter"
        } else if me.state.injury_weeks > 0 {
            "lineup.reason.injured"
        } else if me.state.fatigue > 65.0 {
            "lineup.reason.rest"
        } else {
            "lineup.reason.competition"
        }
        .to_string();
        s.lineup = Some(session.lineup.clone());
        s.session = Some(session);
        s.phase = Phase::PreMatch;
    } else if crate::international::open_window(s) {
        // The national team plays this week (pre-match screen).
    } else {
        simulate_other_fixtures(s);
        end_week(s);
    }
    Ok(())
}

pub fn start_match(s: &mut GameState) -> Result<(), String> {
    if s.phase != Phase::PreMatch {
        return Err("no match to start".into());
    }
    let players = s.players.clone();
    let session = s.session.as_mut().ok_or("missing session")?;
    session.run(&players);
    s.phase = Phase::Match;
    after_match_step(s);
    Ok(())
}

/// Called after every match command; finalises when the whistle blows.
pub fn after_match_step(s: &mut GameState) {
    let finished = s.session.as_ref().map(|m| m.finished).unwrap_or(false);
    if !finished {
        return;
    }
    let session = s.session.as_ref().expect("checked").clone();
    let report = session.report();
    if s.international.current.is_some() {
        crate::international::apply_window_report(s, &report);
    } else {
        apply_report(s, &report, true);
    }
    s.last_report = Some(report);
    s.phase = Phase::PostMatch;
}

pub fn finish_match_day(s: &mut GameState) -> Result<(), String> {
    if s.phase != Phase::PostMatch {
        return Err("match not finished".into());
    }
    s.session = None;
    s.lineup = None;
    crate::international::close_window(s);
    simulate_other_fixtures(s);
    end_week(s);
    Ok(())
}

fn simulate_other_fixtures(s: &mut GameState) {
    let week = s.date.week;
    simulate_fixtures_where(s, |f| f.week == week);
}

/// Simulates every unplayed fixture matching `pick`, in the character's
/// competition and in the background divisions.
pub fn simulate_fixtures_where(s: &mut GameState, pick: impl Fn(&Fixture) -> bool) {
    let home_country = crate::pyramid::home_country(s);
    let mut todo: Vec<(Fixture, u8, bool)> = Vec::new();
    for c in std::iter::once(&s.competition).chain(s.leagues.iter()) {
        // Matches abroad use the statistical level.
        let detailed = crate::pyramid::def(&c.id)
            .map(|d| d.country == home_country)
            .unwrap_or(true);
        for f in &c.fixtures {
            if f.result.is_none() && pick(f) {
                todo.push((f.clone(), c.half_length_minutes, detailed));
            }
        }
    }
    for (f, half, detailed) in todo {
        let home = s.club_by_id(f.home).clone();
        let away = s.club_by_id(f.away).clone();
        if !detailed {
            let r = crate::quick_match::simulate(s.seed, &f, &home, &away, &s.players, half);
            apply_report(s, &r, false);
            continue;
        }
        let mut m = MatchSession::new(
            s.seed,
            &f,
            &home,
            &away,
            &s.players,
            None,
            &Settings::default(),
            half,
        );
        m.run(&s.players);
        let r = m.report();
        apply_report(s, &r, false);
    }
}

/// Applies a match report to the world: result, season stats, form, morale,
/// progression and career consequences.
pub fn apply_report(s: &mut GameState, r: &MatchReport, involves_me: bool) {
    let mut total = s.competition.half_length_minutes * 2;
    // What a match brings depends on the length of the season of ITS
    // competition, not of the character's (senior divisions run in the
    // background while he is still in a youth league).
    let mut season_len = s.competition.weeks_in_season;
    for c in std::iter::once(&mut s.competition).chain(s.leagues.iter_mut()) {
        if let Some(f) = c.fixtures.iter_mut().find(|f| f.id == r.fixture) {
            f.result = Some(FixtureResult {
                home_goals: r.home_goals,
                away_goals: r.away_goals,
            });
            total = c.half_length_minutes * 2;
            season_len = c.weeks_in_season;
            break;
        }
    }
    let me = s.career.player;
    let pace = calendar::match_pace(season_len);
    for l in &r.lines {
        let Some(p) = s.players.get_mut(&l.player) else {
            continue;
        };
        let st = &mut p.season;
        st.appearances += 1;
        if l.started {
            st.starts += 1;
        }
        st.minutes += l.minutes as u32;
        st.goals += l.goals as u32;
        st.assists += l.assists as u32;
        st.shots += l.shots as u32;
        st.shots_on_target += l.shots_on_target as u32;
        st.xg += l.xg;
        st.xa += l.xa;
        st.key_passes += l.key_passes as u32;
        st.rating_sum += l.rating;
        st.yellow_cards += l.yellow_cards as u32;
        st.red_cards += l.red_cards as u32;
        st.tackles += l.tackles as u32;
        st.interceptions += l.interceptions as u32;
        st.saves += l.saves as u32;
        let conceded = match l.side {
            Some(Side::Home) => r.away_goals,
            Some(Side::Away) => r.home_goals,
            None => 1,
        };
        if conceded == 0 && l.minutes as u32 * 2 >= total as u32 {
            st.clean_sheets += 1;
        }
        if r.man_of_the_match == Some(l.player) {
            st.motm += 1;
        }
        p.state.form = (p.state.form * 0.6 + (l.rating * 10.0 - 10.0).clamp(0.0, 100.0) * 0.4)
            .clamp(0.0, 100.0);
        p.state.fatigue = (p.state.fatigue + l.minutes as f32 / 3.2).min(100.0);
        if l.player != me {
            training::match_experience(p, l.minutes, total, l.rating, None, pace);
            // Coaches revise their judgement of everyone, not only of the character.
            p.state.coach_confidence =
                (p.state.coach_confidence + (l.rating - 6.4) * 4.0 * pace).clamp(0.0, 100.0);
        }
    }
    if !involves_me {
        return;
    }
    let my_side = if r.home == s.club {
        Side::Home
    } else {
        Side::Away
    };
    let (gf, ga) = if my_side == Side::Home {
        (r.home_goals, r.away_goals)
    } else {
        (r.away_goals, r.home_goals)
    };
    let line = r.lines.iter().find(|l| l.player == me).cloned();
    let opp_name = s
        .club_by_id(if my_side == Side::Home {
            r.away
        } else {
            r.home
        })
        .name
        .clone();
    let archetype = s.career.archetype;
    let weeks = s.competition.weeks_in_season;
    let pace = calendar::match_pace(weeks);
    let before_totals = s.career.career_totals.clone();

    {
        let p = s.players.get_mut(&me).expect("protagonist");
        let st = &mut p.state;
        let result_morale = match gf.cmp(&ga) {
            std::cmp::Ordering::Greater => 5.0,
            std::cmp::Ordering::Equal => 0.5,
            std::cmp::Ordering::Less => -4.0,
        };
        st.morale = (st.morale + result_morale).clamp(0.0, 100.0);
        match &line {
            Some(l) => {
                st.morale =
                    (st.morale + l.goals as f32 * 5.0 + (l.rating - 6.3) * 4.0).clamp(0.0, 100.0);
                st.confidence = (st.confidence + (l.rating - 6.3) * 6.0 + l.goals as f32 * 3.0)
                    .clamp(0.0, 100.0);
                st.coach_confidence =
                    (st.coach_confidence + (l.rating - 6.4) * 5.0 * pace).clamp(0.0, 100.0);
                st.reputation_local = (st.reputation_local
                    + calendar::reputation_pace(weeks)
                        * (l.goals as f32 * 1.5
                            + if r.man_of_the_match == Some(me) {
                                2.5
                            } else {
                                0.0
                            }))
                .min(100.0);
                training::match_experience(p, l.minutes, total, l.rating, Some(archetype), pace);
            }
            None => {
                st.morale = (st.morale - 5.0).max(0.0);
                st.confidence = (st.confidence - 2.0).max(0.0);
            }
        }
    }
    // Scouts watch good performances.
    if let Some(l) = &line {
        let delta = ((l.rating - 6.6) * 4.0 + l.goals as f32 * 2.5).max(-1.0) * pace;
        s.career.scout_interest = (s.career.scout_interest + delta).clamp(0.0, 100.0);
    }
    s.career.benched_streak = if line.is_some() {
        0
    } else {
        s.career.benched_streak.saturating_add(1)
    };

    // Career totals and journal milestones.
    if let Some(l) = &line {
        let t = &mut s.career.career_totals;
        t.appearances += 1;
        if l.started {
            t.starts += 1;
        }
        t.minutes += l.minutes as u32;
        t.goals += l.goals as u32;
        t.assists += l.assists as u32;
        t.shots += l.shots as u32;
        t.shots_on_target += l.shots_on_target as u32;
        t.xg += l.xg;
        t.xa += l.xa;
        t.key_passes += l.key_passes as u32;
        t.rating_sum += l.rating;
        t.tackles += l.tackles as u32;
        t.interceptions += l.interceptions as u32;
        t.saves += l.saves as u32;
        if ga == 0 && l.minutes as u32 * 2 >= total as u32 {
            t.clean_sheets += 1;
        }
        if r.man_of_the_match == Some(me) {
            t.motm += 1;
        }
        crate::career_table::update_match_records(s, l, &opp_name);
        crate::career_table::goal_milestones(s, before_totals.goals, s.career.career_totals.goals);
        crate::career_table::app_milestones(
            s,
            before_totals.appearances,
            s.career.career_totals.appearances,
        );
        let opp = ("opponent", opp_name.clone());
        if before_totals.appearances == 0 {
            journal(s, "journal.first_match", std::slice::from_ref(&opp), 2);
        }
        if l.started && before_totals.starts == 0 {
            journal(s, "journal.first_start", std::slice::from_ref(&opp), 2);
        }
        if l.goals > 0 && before_totals.goals == 0 {
            journal(s, "journal.first_goal", std::slice::from_ref(&opp), 3);
        }
        if l.assists > 0 && before_totals.assists == 0 {
            journal(s, "journal.first_assist", std::slice::from_ref(&opp), 2);
        }
        if l.goals >= 3 {
            journal(
                s,
                "journal.hat_trick",
                &[opp.clone(), ("goals", l.goals.to_string())],
                3,
            );
        }
        if r.man_of_the_match == Some(me) && before_totals.motm == 0 {
            journal(s, "journal.first_motm", &[opp], 2);
        }
    }
    crate::life::after_match(s, r, my_side, &opp_name);
}

/// Records a weekly progression snapshot (bounded to keep saves small).
fn record_progress(s: &mut GameState) {
    let p = s.protagonist();
    let point = fl_domain::career::ProgressPoint {
        season: s.date.season,
        week: s.date.week,
        age: p.age,
        overall: (p.overall() * 10.0).round() / 10.0,
        form: p.state.form.round(),
        attributes: p
            .position
            .key_attributes()
            .iter()
            .map(|(a, _)| (*a, (p.attributes.get(*a) * 10.0).round() / 10.0))
            .collect(),
    };
    s.career.progress.push(point);
    let len = s.career.progress.len();
    if len > 400 {
        s.career.progress.drain(0..len - 400);
    }
}

pub fn end_week(s: &mut GameState) {
    record_progress(s);
    s.date.week += 1;
    if s.date.week >= s.competition.weeks_in_season {
        season_end(s);
        return;
    }
    s.phase = Phase::Week;
    crate::life::weekly(s);
    crate::narrative::roll_weekly_event(s);
}

fn season_end(s: &mut GameState) {
    let data = GameData::embedded();
    // Background divisions finish their own calendar.
    simulate_fixtures_where(s, |_| true);
    let table = calendar::table(
        &s.competition,
        data.competition_def(&s.competition.id).points_win,
        data.competition_def(&s.competition.id).points_draw,
    );
    let champion = table[0].club;
    let position = table
        .iter()
        .position(|r| r.club == s.club)
        .map(|i| i as u8 + 1)
        .unwrap_or(0);
    let me = s.protagonist().clone();
    let league_players: Vec<_> = s
        .players
        .values()
        .filter(|p| {
            p.club
                .map(|c| s.competition.clubs.contains(&c))
                .unwrap_or(false)
        })
        .collect();
    let club_name = |p: &fl_domain::player::Player| {
        p.club
            .map(|c| s.club_by_id(c).name.clone())
            .unwrap_or_default()
    };
    let mut awards = Vec::new();
    if let Some(top) = league_players
        .iter()
        .filter(|p| p.season.goals > 0)
        .max_by(|a, b| {
            a.season
                .goals
                .cmp(&b.season.goals)
                .then(a.season.minutes.cmp(&b.season.minutes).reverse())
                .then(b.id.cmp(&a.id))
        })
    {
        awards.push(Award {
            key: "award.top_scorer".into(),
            player: top.id,
            player_name: top.full_name(),
            club_name: club_name(top),
            value: top.season.goals.to_string(),
            amount: top.season.goals as f32,
            decimals: 0,
        });
    }
    let min_apps = (s.competition.fixtures.len() as u32 / s.competition.clubs.len() as u32).max(2);
    if let Some(best) = league_players
        .iter()
        .filter(|p| p.season.appearances >= min_apps)
        .max_by(|a, b| {
            a.season
                .avg_rating()
                .total_cmp(&b.season.avg_rating())
                .then(b.id.cmp(&a.id))
        })
    {
        awards.push(Award {
            key: "award.best_player".into(),
            player: best.id,
            player_name: best.full_name(),
            club_name: club_name(best),
            value: format!("{:.2}", best.season.avg_rating()),
            amount: best.season.avg_rating(),
            decimals: 2,
        });
    }
    let avg = me.season.avg_rating();
    let review = if me.season.appearances == 0 {
        "review.no_minutes"
    } else if avg >= 7.0 {
        "review.excellent"
    } else if avg >= 6.6 {
        "review.good"
    } else if avg >= 6.2 {
        "review.average"
    } else {
        "review.difficult"
    };
    let scout = s.career.scout_interest >= 35.0;
    if scout {
        s.career.set_flag("academy_interest");
        journal(s, "journal.scout_interest", &[], 3);
    }
    if champion == s.club {
        journal(
            s,
            "journal.champion",
            &[("club", s.club_ref().name.clone())],
            3,
        );
        let season = s.date.season;
        let params = [
            ("club", s.club_ref().name.clone()),
            ("competition_key", s.competition.name_key.clone()),
            ("age", (me.age + 1).to_string()),
        ];
        crate::legacy::honour(s, season, "honour.league_title", &params);
    }
    for a in &awards {
        if a.player == me.id {
            let key = if a.key == "award.top_scorer" {
                "honour.top_scorer"
            } else {
                "honour.best_player"
            };
            let season = s.date.season;
            let params = [
                ("competition_key", s.competition.name_key.clone()),
                ("age", (me.age + 1).to_string()),
            ];
            crate::legacy::honour(s, season, key, &params);
        }
    }
    journal(
        s,
        "journal.season_end",
        &[
            ("position", position.to_string()),
            ("goals", me.season.goals.to_string()),
            ("apps", me.season.appearances.to_string()),
        ],
        2,
    );
    s.career.season_history.push(SeasonRecord {
        season: s.date.season,
        age: me.age,
        club_name: s.club_ref().name.clone(),
        competition_key: s.competition.name_key.clone(),
        league_position: position,
        stats: me.season.clone(),
        overall_end: me.overall(),
        match_pace: calendar::match_pace(s.competition.weeks_in_season),
    });
    s.season_summary = Some(SeasonSummary {
        season: s.date.season,
        champion,
        table,
        protagonist: me.season.clone(),
        league_position: position,
        awards,
        coach_review_key: review.into(),
        scout_interest: scout,
    });
    s.phase = Phase::SeasonEnd;
    crate::international::season_tournaments(s);
    crate::employment::season_end(s);
    crate::life::season_end(s);
}

pub fn start_next_season(s: &mut GameState) -> Result<(), String> {
    if s.phase != Phase::SeasonEnd {
        return Err("season not finished".into());
    }
    if s.protagonist().age >= crate::legacy::RETIREMENT_MAX_AGE {
        return Err("time to retire".into());
    }
    let mut rng = Rng::stream(s.seed, "new-season", &[s.date.season as u64]);
    for p in s.players.values_mut() {
        p.age += 1;
        p.season = SeasonStats::default();
        p.state.fatigue = 10.0;
        p.state.injury_weeks = 0;
        // Off-season growth spurts differ from player to player.
        let spurt = rng.range_f32(0.0, 2.0) * training::age_factor(p.age);
        for (a, _) in p.position.key_attributes() {
            p.attributes.add(*a, spurt);
        }
        // Physical maturation only concerns young players.
        if p.age <= 20 {
            p.attributes
                .add(fl_domain::Attr::Strength, rng.range_f32(0.5, 2.5));
            p.attributes
                .add(fl_domain::Attr::Speed, rng.range_f32(0.0, 1.5));
        }
    }
    crate::legacy::age_protagonist(s);
    crate::lifecycle::new_season(s);
    crate::international::prune(s);
    let first_id = crate::pyramid::next_fixture_id(s);
    let memberships = crate::pyramid::promotions(s);
    crate::employment::new_season(s);
    if s.career.has_flag("academy_join") && !s.career.has_flag("academy_joined") {
        if s.protagonist().age < 18 && s.career.contract.is_none() {
            join_academy(s);
        } else {
            // Too old for the U16 academy league: the senior game takes over.
            s.career.clear_flag("academy_join");
        }
    }
    crate::pyramid::rebuild(s, memberships, first_id);
    crate::life::new_season(s);
    crate::life::place_rival(s);
    crate::pyramid::prune_youth(s);
    s.date.season += 1;
    s.date.week = 1;
    s.season_summary = None;
    s.last_report = None;
    s.career.benched_streak = 0;
    s.phase = Phase::Week;
    journal(
        s,
        "journal.new_season",
        &[("age", s.protagonist().age.to_string())],
        1,
    );
    crate::narrative::roll_weekly_event(s);
    Ok(())
}

pub fn objectives(s: &GameState) -> Vec<Objective> {
    let p = s.protagonist();
    let matches = s
        .competition
        .fixtures
        .iter()
        .filter(|f| f.home == s.club || f.away == s.club)
        .count() as f32;
    let mut v = vec![Objective {
        key: "objective.appearances".into(),
        target: (matches * 0.67).round(),
        progress: p.season.appearances as f32,
        done: false,
    }];
    let goals_target = match p.position {
        Position::St => 3.0,
        Position::W | Position::Am => 2.0,
        _ => 0.0,
    };
    if goals_target > 0.0 {
        v.push(Objective {
            key: "objective.goals".into(),
            target: goals_target,
            progress: p.season.goals as f32,
            done: false,
        });
    }
    match p.position {
        Position::Gk | Position::Cb => v.push(Objective {
            key: "objective.clean_sheets".into(),
            target: 2.0,
            progress: p.season.clean_sheets as f32,
            done: false,
        }),
        Position::Fb | Position::Dm | Position::Cm => v.push(Objective {
            key: "objective.defensive_actions".into(),
            target: 8.0,
            progress: (p.season.tackles + p.season.interceptions) as f32,
            done: false,
        }),
        _ => {}
    }
    v.push(Objective {
        key: "objective.avg_rating".into(),
        target: 6.6,
        progress: (p.season.avg_rating() * 100.0).round() / 100.0,
        done: false,
    });
    v.push(Objective {
        key: "objective.school".into(),
        target: 50.0,
        progress: s.career.school.round(),
        done: false,
    });
    for o in v.iter_mut() {
        o.done =
            o.progress >= o.target && (o.key != "objective.avg_rating" || p.season.appearances > 0);
    }
    v
}

/// The coach's pecking order at the character's position (deterministic: no noise).
pub fn squad_status(s: &GameState) -> Option<SquadStatus> {
    let club = s.club_ref();
    let me = s.protagonist();
    let pos = me.position;
    let slots = club
        .coach
        .formation
        .slots()
        .iter()
        .filter(|p| **p == pos)
        .count() as u8;
    if slots == 0 {
        return None;
    }
    let mut ranked: Vec<(fl_domain::PlayerId, f32)> = club
        .squad
        .iter()
        .filter_map(|id| s.players.get(id))
        .filter(|p| p.is_available() && (p.position == pos || p.secondary_position == Some(pos)))
        .map(|p| (p.id, crate::match_engine::selection_score(p, pos, club)))
        .collect();
    ranked.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    let idx = ranked.iter().position(|(id, _)| *id == me.id)?;
    let rank = idx as u8 + 1;
    let main_rival = if idx == 0 {
        ranked.get(1)
    } else {
        ranked.get(idx - 1)
    }
    .map(|x| x.0);
    let gap_to_next = ranked.get(1).map(|x| ranked[0].1 - x.1).unwrap_or(99.0);
    let key = if rank == 1 && gap_to_next > 4.0 {
        "status.key_player"
    } else if rank <= slots {
        "status.starter"
    } else if rank == slots + 1 {
        "status.rotation"
    } else {
        "status.backup"
    };
    Some(SquadStatus {
        rank,
        slots,
        competitors: ranked.len() as u8 - 1,
        main_rival,
        key: key.into(),
    })
}

/// Play the character's match without input: decisions and executions come
/// from his attributes (same path as "let my player play to the end").
pub fn auto_play_match(s: &mut GameState) -> Result<(), String> {
    start_match(s)?;
    if s.phase == Phase::Match {
        let players = s.players.clone();
        let m = s.session.as_mut().ok_or("missing session")?;
        m.settings.auto_qte = true;
        if m.pending.is_some() {
            crate::intervention::auto_resolve(m, &players);
        }
        m.run(&players);
        after_match_step(s);
    }
    finish_match_day(s)
}

/// Multi-week advance. Stops on any narrative event or a new injury, so that
/// major moments are never skipped. Equivalent to the same sequence of single
/// commands (tested).
pub fn advance_until(s: &mut GameState, target: AdvanceTarget) -> Result<(), String> {
    if s.phase != Phase::Week {
        return Err("advance_until only from the weekly hub".into());
    }
    if s.narrative.active.is_some() {
        return Err("resolve the pending event first".into());
    }
    for step in 0..64 {
        if step > 0 && (s.narrative.active.is_some() || s.phase == Phase::SeasonEnd) {
            break;
        }
        #[cfg(any(test, feature = "fault-injection"))]
        crate::fault::advance_step(step)?;
        let injured_before = s.protagonist().state.injury_weeks > 0;
        match s.phase {
            Phase::Week => advance_week(s)?,
            Phase::PreMatch => {
                if target == AdvanceTarget::NextMatch {
                    break;
                }
                auto_play_match(s)?;
            }
            _ => break,
        }
        if s.phase == Phase::PreMatch && target == AdvanceTarget::NextMatch {
            break;
        }
        if !injured_before && s.protagonist().state.injury_weeks > 0 {
            break;
        }
    }
    Ok(())
}

/// Trial day evaluation. Deterministic for a given state; returns admission.
pub fn academy_trial(s: &mut GameState, bonus: f32) -> bool {
    let mut rng = Rng::stream(
        s.seed,
        "academy-trial",
        &[s.date.season as u64, s.date.week as u64],
    );
    let p = s.protagonist();
    let score = p.overall()
        + (p.state.form - 50.0) * 0.12
        + s.career.scout_interest * 0.08
        + bonus
        + rng.normal() * 3.0;
    let admitted = score >= ACADEMY_THRESHOLD;
    s.career.clear_flag("academy_trial_pending");
    s.career.clear_flag("academy_admitted");
    s.career.clear_flag("academy_rejected");
    s.career.set_flag(if admitted {
        "academy_admitted"
    } else {
        "academy_rejected"
    });
    s.career.scout_interest = if admitted {
        s.career.scout_interest
    } else {
        10.0
    };
    let key = if admitted {
        "journal.academy_admitted"
    } else {
        "journal.academy_rejected"
    };
    journal(s, key, &[], 3);
    admitted
}

/// Minimum trial score (character overall ± form, scouting, effort, luck).
pub const ACADEMY_THRESHOLD: f32 = 55.0;

/// Moves the character to an academy and its league for the new season.
fn join_academy(s: &mut GameState) {
    let data = GameData::embedded();
    let Some(def) = data
        .competitions
        .iter()
        .find(|c| c.id == "academy_u16")
        .cloned()
    else {
        return;
    };
    let mut rng = Rng::stream(s.seed, "academy-join", &[s.date.season as u64]);
    let ids = ensure_competition_clubs(s, &def, &mut rng);
    let target = ids[rng.range_u32(0, ids.len() as u32 - 1) as usize];
    transfer_protagonist(s, target, &mut rng);
    s.career.set_flag("academy_joined");
    s.career.clear_flag("academy_join");
    let name = s.club_ref().name.clone();
    journal(s, "journal.joined_academy", &[("club", name)], 3);
}

/// Creates (once) the clubs of a competition and their squads; returns their ids
/// in the competition's order.
pub fn ensure_competition_clubs(
    s: &mut GameState,
    def: &crate::data::CompetitionDef,
    rng: &mut Rng,
) -> Vec<fl_domain::ClubId> {
    let data = GameData::embedded();
    let senior = def.age_category == "senior";
    let age = s.protagonist().age;
    let mut ids = Vec::new();
    for key in &def.clubs {
        let cdef = data
            .clubs
            .iter()
            .find(|c| &c.key == key)
            .expect("validated");
        let existing = s.clubs.iter().find(|c| c.name == cdef.name).map(|c| c.id);
        if let Some(club) = s.clubs.iter_mut().find(|c| c.name == cdef.name) {
            // Identity of a club created by an older data set (FOO-10).
            club.city = cdef.city.clone();
            club.primary_color = cdef.primary_color.clone();
            club.secondary_color = cdef.secondary_color.clone();
        }
        let id = existing.unwrap_or_else(|| {
            let id = s.clubs.iter().map(|c| c.id).max().unwrap_or(0) + 1;
            let mut squad = Vec::new();
            let mut shirt = 1u8;
            for (pos, n) in crate::worldgen::SQUAD_TEMPLATE {
                for _ in 0..*n {
                    let pid = s.next_player_id;
                    s.next_player_id += 1;
                    let player_age = if senior {
                        rng.range_u32(18, 33) as u8
                    } else {
                        age
                    };
                    let p = crate::worldgen::gen_player(
                        rng,
                        data,
                        pid,
                        *pos,
                        cdef.squad_level,
                        player_age,
                        Some(id),
                        shirt,
                        &cdef.country,
                    );
                    s.players.insert(pid, p);
                    squad.push(pid);
                    shirt += 1;
                }
            }
            s.clubs.push(fl_domain::world::Club {
                id,
                name: cdef.name.clone(),
                short_name: cdef.short_name.clone(),
                city: cdef.city.clone(),
                primary_color: cdef.primary_color.clone(),
                secondary_color: cdef.secondary_color.clone(),
                reputation: cdef.reputation,
                facilities: cdef.facilities,
                coach: fl_domain::world::Coach {
                    name: cdef.coach.name.clone(),
                    philosophy: cdef.coach.philosophy,
                    formation: cdef.coach.formation,
                    quality: cdef.coach.quality,
                    youth_trust: cdef.coach.youth_trust,
                },
                squad,
            });
            id
        });
        ids.push(id);
    }
    ids
}

/// Moves the character to `target` (the competitions are rebuilt by the caller).
pub fn transfer_protagonist(s: &mut GameState, target: fl_domain::ClubId, rng: &mut Rng) {
    let me = s.career.player;
    let old = s.club;
    if old == target {
        return;
    }
    s.club_by_id_mut(old).squad.retain(|id| *id != me);
    s.club_by_id_mut(target).squad.push(me);
    {
        let p = s.protagonist_mut();
        p.club = Some(target);
        p.state.coach_confidence = 45.0;
        p.state.cohesion = 25.0;
    }
    let mates: Vec<fl_domain::PlayerId> = s
        .club_by_id(target)
        .squad
        .iter()
        .copied()
        .filter(|id| *id != me)
        .collect();
    for m in mates {
        s.career
            .relationships
            .entry(m)
            .or_insert(fl_domain::career::Relationship {
                affinity: rng.range_f32(-5.0, 10.0),
                trust: 15.0,
                memories: vec![],
            });
    }
    s.club = target;
}

//! `football-legacy-sim` — headless simulation, balancing and the local dev bridge.

use fl_domain::contracts::{Command, Phase};
use fl_domain::player::Position;
use fl_simulation::autoplay::{default_input, play_season};
use fl_simulation::data::GameData;
use fl_simulation::intervention::qte_for;
use fl_simulation::match_engine::MatchSession;
use fl_simulation::Engine;
use std::collections::BTreeMap;
use std::time::Instant;

mod bridge;
mod soak;

fn arg<T: std::str::FromStr>(args: &[String], name: &str, default: T) -> T {
    args.windows(2)
        .find(|w| w[0] == name)
        .and_then(|w| w[1].parse().ok())
        .unwrap_or(default)
}

fn usage() {
    eprintln!(
        "football-legacy-sim <command> [options]\n\n\
         Commands:\n  \
         match          --seed N               simulate one league match (character on autopilot)\n  \
         season         --seed N               simulate a full season on autopilot\n  \
         career         --seed N --seasons K   simulate K seasons\n  \
         benchmark      --careers N            time N one-season careers\n  \
         validate-data  [--data-dir DIR]       validate embedded game data, or a data folder (manifest.json)\n  \
         balance-report --matches N --careers K  statistical report vs. targets\n  \
         replay-check   --seed N               verify determinism (replay == original)\n  \
         soak           --careers N --seed S --threads T  whole careers, all positions (acceptance)\n  \
         demo-saves     --db FILE --seed S     demo saves at 13, 18, 26 and 34 (acceptance)\n  \
         serve          --port P --db FILE     local HTTP bridge for the web UI (dev/E2E)"
    );
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let Some(cmd) = args.get(1).map(String::as_str) else {
        usage();
        std::process::exit(2);
    };
    let seed: u32 = arg(&args, "--seed", 42);
    let code = match cmd {
        "match" => cmd_match(seed),
        "season" => cmd_career(seed, 1),
        "career" => cmd_career(seed, arg(&args, "--seasons", 3)),
        "benchmark" => cmd_benchmark(arg(&args, "--careers", 100)),
        "validate-data" => cmd_validate(
            args.windows(2)
                .find(|w| w[0] == "--data-dir")
                .map(|w| w[1].as_str()),
        ),
        "balance-report" => cmd_balance(
            arg(&args, "--matches", 2000),
            arg(&args, "--careers", 200),
            seed,
        ),
        "replay-check" => cmd_replay(seed),
        "soak" => soak::cmd_soak(
            arg(&args, "--careers", 2000),
            seed,
            arg(
                &args,
                "--threads",
                std::thread::available_parallelism().map_or(1, |n| n.get()),
            ),
        ),
        "demo-saves" => soak::cmd_demo_saves(
            &arg(&args, "--db", "target/demo-saves.sqlite".to_string()),
            seed,
        ),
        "serve" => bridge::serve(
            arg(&args, "--port", 7878),
            &arg(&args, "--db", "football-legacy-dev.sqlite".to_string()),
        ),
        _ => {
            usage();
            2
        }
    };
    std::process::exit(code);
}

fn new_engine(seed: u32, pos: Position) -> Engine {
    let mut e = Engine::new();
    e.apply(&Command::NewCareer {
        input: default_input(seed, pos),
    })
    .expect("career");
    e
}

fn cmd_match(seed: u32) -> i32 {
    let mut e = new_engine(seed, Position::St);
    for _ in 0..200 {
        let v = e.view().expect("view");
        let c = match v.phase {
            Phase::Week if v.pending_event.is_some() => Command::ResolveEvent {
                choice: v.pending_event.unwrap().choices[0].id.clone(),
            },
            Phase::Week => Command::AdvanceWeek,
            Phase::PreMatch => Command::StartMatch,
            Phase::Match => Command::MatchSimulateRest,
            _ => break,
        };
        e.apply(&c).expect("command");
    }
    let v = e.view().expect("view");
    let Some(r) = v.last_report else {
        eprintln!("no match played");
        return 1;
    };
    let name = |id: u16| {
        v.clubs
            .iter()
            .find(|c| c.id == id)
            .map(|c| c.name.clone())
            .unwrap_or_default()
    };
    println!(
        "{} {} - {} {}",
        name(r.home),
        r.home_goals,
        r.away_goals,
        name(r.away)
    );
    for ev in &r.events {
        let who = ev
            .player
            .and_then(|p| v.players.get(&p))
            .cloned()
            .unwrap_or_default();
        println!(
            "{:>3}' {:?} {:?} {}{}",
            ev.minute,
            ev.side,
            ev.kind,
            who,
            if ev.by_protagonist { " ★" } else { "" }
        );
    }
    for (label, st) in [("home", &r.home_stats), ("away", &r.away_stats)] {
        println!(
            "{label}: shots {} ({} on target) xG {:.2} passes {}/{} corners {} fouls {} saves {}",
            st.shots,
            st.shots_on_target,
            st.xg,
            st.passes_completed,
            st.passes,
            st.corners,
            st.fouls,
            st.saves
        );
    }
    if let Some(l) = r.lines.iter().find(|l| l.player == v.protagonist.id) {
        println!(
            "character: {} min, {} goals, {} assists, rating {:.1}, interventions {}",
            l.minutes,
            l.goals,
            l.assists,
            l.rating,
            r.interventions.len()
        );
    } else {
        println!("character did not play");
    }
    0
}

fn cmd_career(seed: u32, seasons: u32) -> i32 {
    let mut e = new_engine(seed, Position::St);
    for s in 0..seasons {
        play_season(&mut e, seed as u64 + s as u64, 5000);
        let v = e.view().expect("view");
        let Some(sum) = &v.season_summary else {
            eprintln!("season did not complete");
            return 1;
        };
        println!(
            "Season {} (age {}): {} — pos {} | apps {} starts {} goals {} assists {} avg {:.2} | overall {:.1} | potential {:.1}-{:.1}★ | scout {}",
            sum.season,
            v.protagonist.age,
            v.club.name,
            sum.league_position,
            sum.protagonist.appearances,
            sum.protagonist.starts,
            sum.protagonist.goals,
            sum.protagonist.assists,
            sum.protagonist.avg_rating(),
            v.protagonist.overall,
            v.protagonist.potential.low,
            v.protagonist.potential.high,
            sum.scout_interest
        );
        for row in &sum.table {
            let n = v
                .clubs
                .iter()
                .find(|c| c.id == row.club)
                .map(|c| c.short_name.clone())
                .unwrap_or_default();
            println!(
                "   {n:<4} P{} W{} D{} L{} {}-{} {}pts",
                row.played,
                row.won,
                row.drawn,
                row.lost,
                row.goals_for,
                row.goals_against,
                row.points
            );
        }
        if s + 1 < seasons {
            e.apply(&Command::StartNextSeason).expect("next season");
        }
    }
    let v = e.view().expect("view");
    println!("Journal ({} entries):", v.journal.len());
    for j in v.journal.iter().rev() {
        println!("  S{} W{} — {} {:?}", j.season, j.week, j.key, j.params);
    }
    0
}

fn cmd_benchmark(careers: u32) -> i32 {
    let t0 = Instant::now();
    let mut weeks = 0u64;
    for i in 0..careers {
        let mut e = new_engine(1000 + i, Position::St);
        play_season(&mut e, i as u64, 5000);
        weeks += e.view().map(|v| v.date.week as u64).unwrap_or(0);
    }
    let dt = t0.elapsed();
    println!(
        "{careers} seasons in {:.2}s — {:.1} ms/season, {:.2} ms/week",
        dt.as_secs_f64(),
        dt.as_secs_f64() * 1000.0 / careers as f64,
        dt.as_secs_f64() * 1000.0 / weeks.max(1) as f64
    );
    0
}

fn cmd_validate(data_dir: Option<&str>) -> i32 {
    let loaded;
    let d = match data_dir {
        None => GameData::embedded(),
        Some(dir) => match GameData::from_dir(std::path::Path::new(dir)) {
            Ok(x) => {
                loaded = x;
                &loaded
            }
            Err(e) => {
                for line in e.lines() {
                    eprintln!("ERROR: {line}");
                }
                return 1;
            }
        },
    };
    let p = d.validate();
    if p.is_empty() {
        println!(
            "OK — {} clubs, {} competitions, {} events, {} agents, {} name pools, {} countries, data version {}",
            d.clubs.len(),
            d.competitions.len(),
            d.events.len(),
            d.agents.len(),
            d.names.len(),
            d.countries.len(),
            d.version
        );
        0
    } else {
        for x in p {
            eprintln!("ERROR: {x}");
        }
        1
    }
}

fn cmd_replay(seed: u32) -> i32 {
    let mut e = new_engine(seed, Position::St);
    play_season(&mut e, seed as u64, 5000);
    let s = e.state.clone().expect("state");
    let r = fl_simulation::replay(&s.origin, &s.command_log).expect("replay");
    let a = serde_json::to_string(&s).expect("json");
    let b = serde_json::to_string(&r).expect("json");
    if a == b {
        println!(
            "OK — replay of {} commands is identical ({} bytes)",
            s.command_log.len(),
            a.len()
        );
        0
    } else {
        eprintln!("MISMATCH — determinism broken");
        1
    }
}

#[derive(Default)]
struct Acc {
    n: f64,
    sum: f64,
    sq: f64,
}
impl Acc {
    fn add(&mut self, x: f64) {
        self.n += 1.0;
        self.sum += x;
        self.sq += x * x;
    }
    fn mean(&self) -> f64 {
        if self.n == 0.0 {
            0.0
        } else {
            self.sum / self.n
        }
    }
    fn sd(&self) -> f64 {
        if self.n < 2.0 {
            0.0
        } else {
            ((self.sq - self.sum * self.sum / self.n) / (self.n - 1.0))
                .max(0.0)
                .sqrt()
        }
    }
}

fn check(label: &str, v: f64, lo: f64, hi: f64) -> bool {
    let ok = v >= lo && v <= hi;
    println!(
        "  {:<38} {:>8.3}   target [{lo}, {hi}] {}",
        label,
        v,
        if ok { "OK" } else { "OUT" }
    );
    ok
}

/// QTEs played by the character in a match and his minutes on the pitch,
/// when he played at least 30 minutes.
fn qte_and_minutes(
    r: &fl_domain::matchday::MatchReport,
    me: fl_domain::PlayerId,
) -> Option<(f64, f64)> {
    let minutes = r.lines.iter().find(|l| l.player == me)?.minutes as f64;
    if minutes < 30.0 {
        return None;
    }
    let qte = r
        .interventions
        .iter()
        .filter(|i| qte_for(i.action).is_some())
        .count() as f64;
    Some((qte, minutes))
}

fn cmd_balance(matches: u32, careers: u32, seed: u32) -> i32 {
    println!("# Balance report (seed {seed}, {matches} matches, {careers} careers)");
    println!("Targets are game-design hypotheses for 11-a-side U14 football (2x35 min), not verified data.\n");
    let base = new_engine(seed, Position::St);
    let st = base.state.clone().expect("state");
    let clubs = st.clubs.clone();
    let mut goals = Acc::default();
    let mut shots = Acc::default();
    let mut sot = Acc::default();
    let mut xg = Acc::default();
    let mut pass_acc = Acc::default();
    let mut poss_home = Acc::default();
    let mut cards = Acc::default();
    let mut corners = Acc::default();
    let mut ratings = Acc::default();
    let mut home_win = 0u32;
    let mut draws = 0u32;
    let mut score_dist: BTreeMap<String, u32> = BTreeMap::new();
    let mut goals_by_pos: BTreeMap<String, u32> = BTreeMap::new();
    let mut xg_vs_goals = (0.0f64, 0.0f64);
    let mut stat_mismatch = 0u32;
    let fixtures = st.competition.fixtures.clone();
    for i in 0..matches {
        let mut f = fixtures[(i as usize) % fixtures.len()].clone();
        f.id = 10_000 + i;
        let home = clubs.iter().find(|c| c.id == f.home).expect("club");
        let away = clubs.iter().find(|c| c.id == f.away).expect("club");
        let mut m = MatchSession::new(
            seed as u64 + i as u64,
            &f,
            home,
            away,
            &st.players,
            None,
            &Default::default(),
            st.competition.half_length_minutes,
        );
        m.run(&st.players);
        let r = m.report();
        let total = (r.home_goals + r.away_goals) as f64;
        goals.add(total);
        for s in [&r.home_stats, &r.away_stats] {
            shots.add(s.shots as f64);
            sot.add(s.shots_on_target as f64);
            xg.add(s.xg as f64);
            pass_acc.add(s.pass_accuracy() as f64);
            cards.add(s.yellow_cards as f64);
            corners.add(s.corners as f64);
        }
        xg_vs_goals.0 += (r.home_stats.xg + r.away_stats.xg) as f64;
        xg_vs_goals.1 += total;
        let ph = r.home_stats.possessions as f64
            / (r.home_stats.possessions + r.away_stats.possessions).max(1) as f64;
        poss_home.add(ph);
        if r.home_goals > r.away_goals {
            home_win += 1;
        } else if r.home_goals == r.away_goals {
            draws += 1;
        }
        let key = format!(
            "{}-{}",
            r.home_goals.max(r.away_goals).min(5),
            r.home_goals.min(r.away_goals).min(5)
        );
        *score_dist.entry(key).or_default() += 1;
        // Consistency: individual goals == team goals.
        let lg: u32 = r.lines.iter().map(|l| l.goals as u32).sum();
        if lg != total as u32 {
            stat_mismatch += 1;
        }
        let eg = r
            .events
            .iter()
            .filter(|e| {
                matches!(
                    e.kind,
                    fl_domain::matchday::MatchEventKind::Goal
                        | fl_domain::matchday::MatchEventKind::PenaltyGoal
                )
            })
            .count() as u32;
        if eg != total as u32 {
            stat_mismatch += 1;
        }
        for l in &r.lines {
            ratings.add(l.rating as f64);
            if l.goals > 0 {
                let pos = format!("{:?}", l.position.unwrap_or(Position::Cm));
                *goals_by_pos.entry(pos).or_default() += l.goals as u32;
            }
        }
    }
    let mut ok = true;
    println!("## Matches");
    ok &= check("goals per match", goals.mean(), 2.3, 3.6);
    ok &= check("goals per match (sd)", goals.sd(), 1.2, 2.2);
    ok &= check("shots per team", shots.mean(), 8.0, 15.0);
    ok &= check("shots on target per team", sot.mean(), 2.5, 6.0);
    ok &= check("xG per team", xg.mean(), 1.0, 1.8);
    ok &= check(
        "total goals / total xG",
        xg_vs_goals.1 / xg_vs_goals.0.max(1e-9),
        0.8,
        1.2,
    );
    ok &= check("pass accuracy", pass_acc.mean(), 0.7, 0.86);
    ok &= check("home possession share", poss_home.mean(), 0.47, 0.56);
    ok &= check("yellow cards per team", cards.mean(), 0.5, 2.2);
    ok &= check("corners per team", corners.mean(), 2.5, 7.0);
    ok &= check("average player rating", ratings.mean(), 6.2, 6.8);
    ok &= check("player rating sd", ratings.sd(), 0.35, 1.1);
    ok &= check(
        "home win rate",
        home_win as f64 / matches as f64,
        0.35,
        0.55,
    );
    ok &= check("draw rate", draws as f64 / matches as f64, 0.15, 0.32);
    ok &= check(
        "goal/event consistency errors",
        stat_mismatch as f64,
        0.0,
        0.0,
    );
    println!("  score distribution (winner-loser): {:?}", score_dist);
    println!("  goals by position: {:?}", goals_by_pos);

    println!("\n## Careers (character on autopilot, 1 season each)");
    let mut apps = Acc::default();
    let mut starts = Acc::default();
    let mut c_goals = Acc::default();
    let mut c_rating = Acc::default();
    let mut c_inter = Acc::default();
    let mut c_qte90 = Acc::default();
    let mut ovr_gain = Acc::default();
    let mut events_seen = Acc::default();
    let mut distinct_events: BTreeMap<String, u32> = BTreeMap::new();
    let t0 = Instant::now();
    for i in 0..careers {
        let mut e = new_engine(seed.wrapping_mul(31).wrapping_add(i), Position::St);
        let ovr0 = e.view().expect("view").protagonist.overall as f64;
        play_season(&mut e, i as u64, 5000);
        let s = e.state.as_ref().expect("state");
        let v = e.view().expect("view");
        apps.add(v.protagonist.season.appearances as f64);
        starts.add(v.protagonist.season.starts as f64);
        c_goals.add(v.protagonist.season.goals as f64);
        if v.protagonist.season.appearances > 0 {
            c_rating.add(v.protagonist.season.avg_rating() as f64);
        }
        ovr_gain.add(v.protagonist.overall as f64 - ovr0);
        let n_ev: u16 = s.narrative.counts.values().sum();
        events_seen.add(n_ev as f64);
        for (k, c) in &s.narrative.counts {
            *distinct_events.entry(k.clone()).or_default() += *c as u32;
        }
        let inter = s
            .command_log
            .iter()
            .filter(|c| matches!(c, Command::StartMatch))
            .count();
        let _ = inter;
        if let Some(r) = &s.last_report {
            c_inter.add(r.interventions.len() as f64);
            if let Some((q, min)) = qte_and_minutes(r, s.career.player) {
                c_qte90.add(q * 90.0 / min);
            }
        }
    }
    let dt = t0.elapsed();
    ok &= check("character appearances / 6", apps.mean(), 3.6, 6.0);
    ok &= check("character starts / 6", starts.mean(), 2.1, 4.8);
    ok &= check("character goals per season", c_goals.mean(), 1.0, 6.0);
    ok &= check("character average rating", c_rating.mean(), 6.1, 7.2);
    ok &= check("interventions in last match", c_inter.mean(), 1.0, 14.0);
    ok &= check(
        "QTE per 90 min (last match, >=30 min)",
        c_qte90.mean(),
        9.0,
        11.0,
    );
    ok &= check("overall gain over a season", ovr_gain.mean(), 1.5, 6.0);
    ok &= check("narrative events per season", events_seen.mean(), 3.0, 9.0);
    println!("  event frequency: {:?}", distinct_events);
    // Repetition: no ordinary (non scripted, non follow-up) event in more than 60% of first seasons.
    let data = GameData::embedded();
    let max_share = distinct_events
        .iter()
        .filter(|(k, _)| data.events.iter().any(|e| &e.id == *k && !e.follow_up_only))
        .map(|(_, c)| *c as f64 / careers.max(1) as f64)
        .fold(0.0, f64::max);
    ok &= check(
        "max share of careers with a given event",
        max_share,
        0.0,
        0.6,
    );
    println!(
        "  timing: {:.1} ms per simulated season",
        dt.as_secs_f64() * 1000.0 / careers.max(1) as f64
    );
    println!("\n## Other positions (character on autopilot, 1 season each)");
    for pos in [Position::W, Position::Cm, Position::Cb, Position::Gk] {
        let n = (careers / 2).max(20);
        let mut rating = Acc::default();
        let mut inter = Acc::default();
        let mut qte90 = Acc::default();
        let mut apps = Acc::default();
        let mut def_actions = Acc::default();
        for i in 0..n {
            let mut e = new_engine(seed.wrapping_mul(17).wrapping_add(i), pos);
            play_season(&mut e, i as u64, 5000);
            let s = e.state.as_ref().expect("state");
            let st = &s.protagonist().season;
            apps.add(st.appearances as f64);
            if st.appearances > 0 {
                rating.add(st.avg_rating() as f64);
            }
            def_actions.add((st.tackles + st.interceptions + st.saves) as f64);
            if let Some(r) = &s.last_report {
                if r.lines
                    .iter()
                    .any(|l| l.player == s.career.player && l.minutes >= 30)
                {
                    inter.add(r.interventions.len() as f64);
                }
                if let Some((q, min)) = qte_and_minutes(r, s.career.player) {
                    qte90.add(q * 90.0 / min);
                }
            }
        }
        let label = format!("{pos:?}");
        ok &= check(&format!("{label}: appearances / 6"), apps.mean(), 3.0, 6.0);
        ok &= check(&format!("{label}: average rating"), rating.mean(), 6.0, 7.2);
        ok &= check(
            &format!("{label}: interventions (last match, >=30 min)"),
            inter.mean(),
            1.0,
            14.0,
        );
        ok &= check(
            &format!("{label}: QTE per 90 min (last match, >=30 min)"),
            qte90.mean(),
            9.0,
            11.0,
        );
        println!(
            "  {label}: tackles+interceptions+saves per season {:.1}",
            def_actions.mean()
        );
    }

    println!(
        "\n## Youth pathway (striker, 4 seasons + start of the 5th, autopilot with random choices)"
    );
    {
        let n = careers.max(50);
        let (mut interest, mut trial, mut admitted, mut joined) = (0u32, 0u32, 0u32, 0u32);
        for i in 0..n {
            let mut e = new_engine(seed.wrapping_mul(7).wrapping_add(i), Position::St);
            for season in 0..4u64 {
                play_season(&mut e, i as u64 * 10 + season, 5000);
                if season < 3 {
                    let _ = e.apply(&Command::StartNextSeason);
                }
            }
            // Invitations stop at 16: a player admitted during his fourth
            // season joins when the fifth one starts, which is counted too.
            let _ = e.apply(&Command::StartNextSeason);
            let s = e.state.as_ref().expect("state");
            let j = |k: &str| s.career.journal.iter().any(|x| x.key == k);
            interest += s
                .career
                .journal
                .iter()
                .any(|x| x.key == "journal.scout_interest" && x.season <= 3)
                as u32;
            trial += j("journal.academy_trial") as u32;
            admitted += j("journal.academy_admitted") as u32;
            joined += j("journal.joined_academy") as u32;
        }
        let f = |x: u32| x as f64 / n as f64;
        println!(
            "  scouted {:.2}, trial {:.2}, admitted {:.2}, joined {:.2}",
            f(interest),
            f(trial),
            f(admitted),
            f(joined)
        );
        ok &= check(
            "share of careers scouted in 3 seasons",
            f(interest),
            0.3,
            0.9,
        );
        let admit_rate = admitted as f64 / trial.max(1) as f64;
        ok &= check("academy admission rate after a trial", admit_rate, 0.3, 0.8);
        ok &= check("share of careers joining an academy", f(joined), 0.02, 0.45);
    }

    println!("\n## First professional contract (striker, 6 seasons, autopilot)");
    {
        let n = (careers / 2).max(40);
        let (mut agent, mut offered17, mut offered_any, mut released) = (0u32, 0u32, 0u32, 0u32);
        let mut first_wage = Acc::default();
        for i in 0..n {
            let mut e = new_engine(seed.wrapping_mul(13).wrapping_add(i), Position::St);
            for season in 0..6u64 {
                play_season(&mut e, i as u64 * 10 + season, 5000);
                let v = e.view().expect("view");
                if let Some(o) = v.contract.offers.first() {
                    if v.protagonist.age == 17 {
                        offered17 += 1;
                    }
                    if v.contract.current.is_none() {
                        first_wage.add(o.terms.monthly_wage as f64);
                        // Autopilot signs the first offer as proposed.
                        let _ = e.apply(&Command::AnswerOffer {
                            offer: o.id,
                            accept: true,
                        });
                    }
                }
                if season < 5 {
                    let _ = e.apply(&Command::StartNextSeason);
                }
            }
            let s = e.state.as_ref().expect("state");
            agent += s.career.agent.is_some() as u32;
            offered_any += s
                .career
                .journal
                .iter()
                .any(|j| j.key == "journal.contract_offers") as u32;
            released += s.career.journal.iter().any(|j| j.key == "journal.released") as u32;
        }
        let f = |x: u32| x as f64 / n as f64;
        println!(
            "  agent {:.2}, offer at 17 {:.2}, offer by 18 {:.2}, released {:.2}, first wage {:.0}",
            f(agent),
            f(offered17),
            f(offered_any),
            f(released),
            first_wage.mean()
        );
        ok &= check("share of careers with an agent by 18", f(agent), 0.4, 1.0);
        ok &= check(
            "share of careers offered a pro contract by 18",
            f(offered_any),
            0.2,
            0.8,
        );
        ok &= check(
            "share of careers released by an academy",
            f(released),
            0.0,
            0.25,
        );
        if offered_any > 0 {
            ok &= check(
                "first monthly salary (EUR)",
                first_wage.mean(),
                1200.0,
                6000.0,
            );
        }
    }

    println!("\n## Senior pyramid (striker, 8 seasons, autopilot signs the first offer)");
    {
        let n = (careers / 4).max(30);
        let (mut senior19, mut pro20, mut loans, mut transfers, mut moves) =
            (0u32, 0u32, 0u32, 0u32, 0u32);
        let mut rating = Acc::default();
        let mut apps = Acc::default();
        let mut d1_goals = Acc::default();
        for i in 0..n {
            let mut e = new_engine(seed.wrapping_mul(29).wrapping_add(i), Position::St);
            for season in 0..8u64 {
                play_season(&mut e, i as u64 * 10 + season, 5000);
                let v = e.view().expect("view");
                if v.protagonist.age >= 18 {
                    apps.add(v.protagonist.season.appearances as f64);
                    if v.protagonist.season.appearances > 0 {
                        rating.add(
                            (v.protagonist.season.rating_sum
                                / v.protagonist.season.appearances as f32)
                                as f64,
                        );
                    }
                }
                if v.protagonist.age == 19 && v.league.tier > 0 {
                    senior19 += 1;
                }
                if v.protagonist.age == 20 && (1..=2).contains(&v.league.tier) {
                    pro20 += 1;
                }
                for l in std::iter::once(&v.league).chain(v.other_leagues.iter()) {
                    if l.tier == 1 {
                        let g: u32 = l
                            .fixtures
                            .iter()
                            .filter_map(|f| f.result.as_ref())
                            .map(|r| (r.home_goals + r.away_goals) as u32)
                            .sum();
                        let m = l.fixtures.iter().filter(|f| f.result.is_some()).count();
                        if m > 0 {
                            d1_goals.add(g as f64 / m as f64);
                        }
                    }
                }
                if let Some(o) = v
                    .contract
                    .offers
                    .iter()
                    .find(|o| o.status == fl_domain::employment::OfferStatus::Open)
                {
                    let _ = e.apply(&Command::AnswerOffer {
                        offer: o.id,
                        accept: true,
                    });
                }
                if season < 7 {
                    let _ = e.apply(&Command::StartNextSeason);
                }
            }
            let s = e.state.as_ref().expect("state");
            let j = |k: &str| s.career.journal.iter().any(|x| x.key == k);
            loans += j("journal.loan_start") as u32;
            transfers += j("journal.transfer_agreed") as u32;
            moves += (j("journal.club_promoted") || j("journal.club_relegated")) as u32;
        }
        let f = |x: u32| x as f64 / n as f64;
        println!(
            "  senior at 19 {:.2}, pro club at 20 {:.2}, loan {:.2}, transfer {:.2}, promoted/relegated {:.2}",
            f(senior19),
            f(pro20),
            f(loans),
            f(transfers),
            f(moves)
        );
        ok &= check(
            "share of careers in senior football at 19",
            f(senior19),
            0.95,
            1.0,
        );
        ok &= check("share of careers at a pro club at 20", f(pro20), 0.15, 0.75);
        // 34 match days since FOO-10 (10 before): same share of the season.
        ok &= check("senior seasons: appearances", apps.mean(), 14.0, 34.0);
        ok &= check("senior seasons: average rating", rating.mean(), 6.0, 7.4);
        ok &= check("Pro League 1: goals per match", d1_goals.mean(), 2.0, 3.6);
        println!("  loans and transfers are reported, not targeted (autopilot accepts any offer)");
    }

    println!("\n## National teams (striker, 8 seasons, autopilot)");
    {
        let n = (careers / 4).max(30);
        let (mut youth_cap, mut senior_cap, mut won) = (0u32, 0u32, 0u32);
        let mut rating = Acc::default();
        for i in 0..n {
            let mut e = new_engine(seed.wrapping_mul(37).wrapping_add(i), Position::St);
            for season in 0..8u64 {
                play_season(&mut e, i as u64 * 10 + season, 5000);
                if let Some(o) = e.view().expect("view").contract.offers.first() {
                    let _ = e.apply(&Command::AnswerOffer {
                        offer: o.id,
                        accept: true,
                    });
                }
                if season < 7 {
                    let _ = e.apply(&Command::StartNextSeason);
                }
            }
            let s = e.state.as_ref().expect("state");
            let y = &s.career.youth_international_totals;
            youth_cap += (y.appearances > 0) as u32;
            senior_cap += (s.career.international_totals.appearances > 0) as u32;
            if y.appearances > 0 {
                rating.add((y.rating_sum / y.appearances as f32) as f64);
            }
            won += s.career.tournaments.iter().any(|t| {
                t.called_up && t.stage == Some(fl_domain::employment::TournamentStage::Winner)
            }) as u32;
        }
        let f = |x: u32| x as f64 / n as f64;
        println!(
            "  youth caps {:.2}, senior caps {:.2}, tournament won {:.2}",
            f(youth_cap),
            f(senior_cap),
            f(won)
        );
        ok &= check("share of careers with a youth cap", f(youth_cap), 0.1, 0.7);
        ok &= check(
            "share of careers with a senior cap by 20",
            f(senior_cap),
            0.0,
            0.25,
        );
        if youth_cap > 0 {
            ok &= check(
                "youth internationals: average rating",
                rating.mean(),
                5.8,
                7.6,
            );
        }
    }

    println!("\n## Senior international window (striker forced to a star level, 3 senior seasons)");
    {
        // FOO-10 (review 2): once a senior club played every week of the
        // season, the window never opened for a senior; the check above could
        // not tell (0.00 on `main` too, a normal career is not good enough by 20).
        let n = (careers / 4).max(30);
        let mut capped = 0u32;
        let mut caps = Acc::default();
        for i in 0..n {
            let mut e = new_engine(seed.wrapping_mul(53).wrapping_add(i), Position::St);
            play_season(&mut e, i as u64 * 10, 5000);
            {
                let s = e.state.as_mut().expect("state");
                s.protagonist_mut().age = 23;
                s.protagonist_mut().attributes = fl_domain::Attributes::uniform(88.0);
                s.offers.clear();
            }
            let _ = e.apply(&Command::StartNextSeason);
            for season in 0..3u64 {
                let s = e.state.as_mut().expect("state");
                s.protagonist_mut().attributes = fl_domain::Attributes::uniform(88.0);
                play_season(&mut e, i as u64 * 10 + 1 + season, 5000);
                if season < 2 {
                    let _ = e.apply(&Command::StartNextSeason);
                }
            }
            let n_caps = e
                .state
                .as_ref()
                .expect("state")
                .career
                .international_totals
                .appearances;
            capped += (n_caps > 0) as u32;
            caps.add(n_caps as f64);
        }
        let f = |x: u32| x as f64 / n as f64;
        println!(
            "  careers with a senior cap {:.2}, caps per career {:.2}",
            f(capped),
            caps.mean()
        );
        ok &= check(
            "share of star careers with a senior cap",
            f(capped),
            0.5,
            1.0,
        );
        // The share alone does not see a window that no longer opens: the
        // tournaments alone still select 100 % of star careers. What the
        // window brings is the yearly match: 7.7 caps per career over 3 senior
        // seasons with it, 4.9 without (`reserved_weeks` returning week 0).
        ok &= check("senior caps per star career", caps.mean(), 6.0, 10.0);
    }

    println!("\n## Rival, media and money (striker, 8 seasons, autopilot)");
    {
        let n = (careers / 4).max(30);
        let (mut met, mut sponsor, mut same_league, mut seasons) = (0u32, 0u32, 0u32, 0u32);
        let mut headlines = Acc::default();
        let mut savings = Acc::default();
        for i in 0..n {
            let mut e = new_engine(seed.wrapping_mul(41).wrapping_add(i), Position::St);
            for season in 0..8u64 {
                play_season(&mut e, i as u64 * 10 + season, 5000);
                let v = e.view().expect("view");
                if let Some(o) = v.contract.offers.first() {
                    let _ = e.apply(&Command::AnswerOffer {
                        offer: o.id,
                        accept: true,
                    });
                }
                if let Some(o) = v.life.sponsor_offers.first() {
                    let _ = e.apply(&Command::AnswerSponsor {
                        offer: o.id,
                        accept: true,
                    });
                }
                {
                    let s = e.state.as_ref().expect("state");
                    // Counted per season: the feed itself is capped at 40 items.
                    headlines.add(
                        s.career
                            .headlines
                            .iter()
                            .filter(|h| h.season == s.date.season)
                            .count() as f64,
                    );
                    if let Some(r) = &s.career.rivalry {
                        seasons += 1;
                        if s.players
                            .get(&r.rival)
                            .and_then(|p| p.club)
                            .map(|c| s.competition.clubs.contains(&c))
                            == Some(true)
                        {
                            same_league += 1;
                        }
                    }
                }
                if season < 7 {
                    let _ = e.apply(&Command::StartNextSeason);
                }
            }
            let s = e.state.as_ref().expect("state");
            met += s
                .career
                .rivalry
                .as_ref()
                .map(|r| r.meetings >= 3)
                .unwrap_or(false) as u32;
            sponsor += s
                .career
                .journal
                .iter()
                .any(|j| j.key == "journal.sponsor_signed") as u32;
            savings.add(s.career.finances.savings as f64);
        }
        let f = |x: u32| x as f64 / n as f64;
        println!(
            "  rival met 3+ times {:.2}, rival in the same league {:.2}, sponsor {:.2}, headlines/season {:.1}, savings at 20 {:.0}",
            f(met),
            same_league as f64 / seasons.max(1) as f64,
            f(sponsor),
            headlines.mean(),
            savings.mean()
        );
        ok &= check(
            "share of careers meeting the rival 3+ times",
            f(met),
            0.5,
            1.0,
        );
        ok &= check(
            "seasons with the rival in the same league",
            same_league as f64 / seasons.max(1) as f64,
            0.8,
            1.0,
        );
        ok &= check(
            "share of careers with a sponsor by 20",
            f(sponsor),
            0.1,
            0.8,
        );
        ok &= check("headlines per season", headlines.mean(), 0.5, 8.0);
        ok &= check("savings at 20 (EUR)", savings.mean(), 0.0, 400_000.0);
    }

    println!("\n## Whole careers (striker, autopilot until retirement)");
    {
        let n = (careers / 10).max(12);
        let mut retire_age = Acc::default();
        let mut peak_age = Acc::default();
        let mut decline = Acc::default();
        let mut goals_per_app = Acc::default();
        // (goals, appearances, seasons) in youth then senior competitions.
        let mut by_level = [(0.0f64, 0.0f64, 0.0f64); 2];
        // Senior seasons by age bracket: goals, xG, appearances, rating, overall, seasons.
        let mut by_age_senior = [[0.0f64; 8]; 3];
        let mut legacy = Acc::default();
        let mut seasons_played = Acc::default();
        // FOO-33: narrative events per season by age bracket (age during the season).
        let brackets: [(&str, u8, u8); 5] = [
            ("13-15", 13, 15),
            ("16-18", 16, 18),
            ("19-24", 19, 24),
            ("25-29", 25, 29),
            ("30+", 30, u8::MAX),
        ];
        let mut by_bracket = [(0u32, 0u32); 5];
        for i in 0..n {
            let mut e = new_engine(seed.wrapping_mul(43).wrapping_add(i), Position::St);
            let mut best = (0.0f32, 0u8);
            let mut by_age: Vec<(u8, f32)> = Vec::new();
            for season in 0..30u64 {
                let before = e.state.as_ref().expect("state").narrative.counts.clone();
                play_season(&mut e, i as u64 * 10 + season, 5000);
                {
                    let s = e.state.as_ref().expect("state");
                    let fired: u16 = s
                        .narrative
                        .counts
                        .iter()
                        .map(|(k, v)| v - before.get(k).copied().unwrap_or(0))
                        .sum();
                    let age = s.protagonist().age;
                    if let Some(b) = brackets
                        .iter()
                        .position(|(_, lo, hi)| (*lo..=*hi).contains(&age))
                    {
                        by_bracket[b].0 += fired as u32;
                        by_bracket[b].1 += 1;
                    }
                }
                let v = e.view().expect("view");
                by_age.push((v.protagonist.age, v.protagonist.overall));
                if v.protagonist.overall > best.0 {
                    best = (v.protagonist.overall, v.protagonist.age);
                }
                if let Some(o) = v
                    .contract
                    .offers
                    .iter()
                    .find(|o| o.status == fl_domain::employment::OfferStatus::Open)
                {
                    let _ = e.apply(&Command::AnswerOffer {
                        offer: o.id,
                        accept: true,
                    });
                }
                let v = e.view().expect("view");
                let age = v.protagonist.age;
                // Autopilot: retires at 35, or from 33 without a contract.
                if v.retirement.can_retire
                    && (age >= 35
                        || v.retirement.forced
                        || (age >= 33 && v.contract.current.is_none()))
                {
                    let _ = e.apply(&Command::Retire);
                    break;
                }
                let _ = e.apply(&Command::StartNextSeason);
            }
            let s = e.state.as_ref().expect("state");
            if s.career.retired_season.is_some() {
                retire_age.add(s.protagonist().age as f64);
            }
            // Start of the plateau: first age within one point of the best level.
            if let Some((a, _)) = by_age.iter().find(|(_, o)| *o >= best.0 - 1.0) {
                peak_age.add(*a as f64);
            }
            let at = |age: u8| by_age.iter().find(|(a, _)| *a == age).map(|x| x.1);
            if let (Some(o28), Some(o33)) = (at(28), at(33)) {
                decline.add((o33 - o28) as f64);
            }
            let t = &s.career.career_totals;
            goals_per_app.add(t.goals as f64 / t.appearances.max(1) as f64);
            for r in &s.career.season_history {
                let senior = GameData::embedded()
                    .competitions
                    .iter()
                    .any(|c| c.name_key == r.competition_key && c.tier > 0);
                let k = senior as usize;
                by_level[k].0 += r.stats.goals as f64;
                by_level[k].1 += r.stats.appearances as f64;
                by_level[k].2 += 1.0;
                if senior {
                    let b = match r.age {
                        0..=21 => 0,
                        22..=26 => 1,
                        _ => 2,
                    };
                    let row = &mut by_age_senior[b];
                    row[0] += r.stats.goals as f64;
                    row[1] += r.stats.xg as f64;
                    row[2] += r.stats.appearances as f64;
                    row[3] += r.stats.rating_sum as f64;
                    row[4] += r.overall_end as f64;
                    row[5] += 1.0;
                    row[6] += r.stats.minutes as f64;
                    row[7] += r.stats.starts as f64;
                }
            }
            legacy.add(fl_simulation::legacy::legacy_score(s) as f64);
            seasons_played.add(s.career.season_history.len() as f64);
        }
        println!(
            "  retired {:.0}/{n}, seasons {:.1}, legacy {:.0}",
            retire_age.n,
            seasons_played.mean(),
            legacy.mean()
        );
        for (label, (g, a, n_seasons)) in ["youth", "senior"].iter().zip(by_level) {
            println!(
                "  goals per appearance, {label} seasons: {:.3} ({a:.0} appearances over {n_seasons:.0} seasons)",
                g / a.max(1.0)
            );
        }
        for (label, r) in ["<= 21", "22-26", ">= 27"].iter().zip(by_age_senior) {
            let a = r[2].max(1.0);
            println!(
                "    senior {label:<6} goals/app {:.3}, xG/app {:.3}, goals/90 {:.3}, min/app {:.1}, starts/app {:.2}, rating {:.2}, overall {:.1} ({:.0} appearances, {:.0} seasons)",
                r[0] / a,
                r[1] / a,
                r[0] * 90.0 / r[6].max(1.0),
                r[6] / a,
                r[7] / a,
                r[3] / a,
                r[4] / r[5].max(1.0),
                r[2],
                r[5]
            );
        }
        ok &= check("retirement age", retire_age.mean(), 33.0, 40.0);
        ok &= check(
            "age reaching the peak level (within 1 point)",
            peak_age.mean(),
            23.0,
            30.0,
        );
        ok &= check("overall change from 28 to 33", decline.mean(), -12.0, -1.0);
        ok &= check(
            "career goals per appearance (striker)",
            goals_per_app.mean(),
            0.2,
            0.9,
        );
        println!("  narrative events per season by age (informative; adult target 6 to 7):");
        for ((label, ..), (events, seasons)) in brackets.iter().zip(by_bracket) {
            println!(
                "    {label:<6} {:>5.2} ({events} events, {seasons} seasons)",
                events as f64 / seasons.max(1) as f64
            );
        }
    }

    println!("\n## Youth events at 30 (striker forced to 30, 200 seasons, autopilot)");
    {
        // FOO-33: events written for teenagers never reach a 30-year-old.
        let youth: Vec<&str> = GameData::embedded()
            .events
            .iter()
            .filter(|e| {
                e.tags.iter().any(|t| t == "youth_only")
                    || e.conditions.iter().any(|c| {
                        matches!(c, fl_simulation::narrative::Condition::AgeBetween { max, .. } if *max <= 18)
                    })
            })
            .map(|e| e.id.as_str())
            .collect();
        let (mut seasons, mut fired, mut events) = (0u32, 0u32, 0u32);
        for i in 0..50u32 {
            let mut e = new_engine(seed.wrapping_mul(59).wrapping_add(i), Position::St);
            {
                let s = e.state.as_mut().expect("state");
                s.protagonist_mut().age = 30;
                s.narrative.active = None;
            }
            for season in 0..4u64 {
                let before = e.state.as_ref().expect("state").narrative.counts.clone();
                play_season(&mut e, i as u64 * 10 + season, 5000);
                let s = e.state.as_ref().expect("state");
                seasons += 1;
                for (k, v) in &s.narrative.counts {
                    let d = (v - before.get(k).copied().unwrap_or(0)) as u32;
                    events += d;
                    if youth.contains(&k.as_str()) {
                        fired += d;
                    }
                }
                e.state.as_mut().expect("state").offers.clear();
                if e.apply(&Command::StartNextSeason).is_err() {
                    break;
                }
            }
        }
        println!(
            "  {seasons} seasons, {events} events, {} youth events watched (incl. older_player_advice, scout_in_stands)",
            youth.len()
        );
        ok &= check("youth events fired at 30+", fired as f64, 0.0, 0.0);
        ok &= check("seasons simulated at 30+", seasons as f64, 200.0, 200.0);
    }

    println!("\n## Senior narrative (striker, 18 to 27, autopilot)");
    {
        let n = (careers / 20).max(10);
        let mut counts: std::collections::BTreeMap<String, u32> = Default::default();
        let (mut seasons, mut size) = (0u32, Acc::default());
        for i in 0..n {
            let mut e = new_engine(seed.wrapping_mul(53).wrapping_add(i), Position::St);
            for season in 0..14u64 {
                let before = e.state.as_ref().expect("state").narrative.counts.clone();
                play_season(&mut e, i as u64 * 10 + season, 5000);
                let s = e.state.as_ref().expect("state");
                if s.protagonist().age >= 18 {
                    seasons += 1;
                    for (k, v) in &s.narrative.counts {
                        let d = v - before.get(k).copied().unwrap_or(0);
                        if d > 0 {
                            *counts.entry(k.clone()).or_default() += d as u32;
                        }
                    }
                }
                if season == 13 {
                    size.add(serde_json::to_vec(s).map(|b| b.len()).unwrap_or(0) as f64);
                }
                let v = e.view().expect("view");
                if let Some(o) = v
                    .contract
                    .offers
                    .iter()
                    .find(|o| o.status == fl_domain::employment::OfferStatus::Open)
                {
                    let _ = e.apply(&Command::AnswerOffer {
                        offer: o.id,
                        accept: true,
                    });
                }
                let _ = e.apply(&Command::StartNextSeason);
            }
        }
        let total: u32 = counts.values().sum();
        let top = counts.values().copied().max().unwrap_or(0);
        println!(
            "  {} events in {seasons} senior seasons, {} distinct, save size at 26 {:.0} kB",
            total,
            counts.len(),
            size.mean() / 1000.0
        );
        ok &= check(
            "senior seasons: narrative events per season",
            total as f64 / seasons.max(1) as f64,
            2.0,
            8.0,
        );
        ok &= check(
            "senior seasons: share of the most frequent event",
            top as f64 / total.max(1) as f64,
            0.0,
            0.25,
        );
        // 90 senior clubs of 18 players, 34-match-day seasons (FOO-10): about 2.3x
        // the former 30 clubs; the import limit is 16 MB.
        ok &= check("save size at 26 (kB)", size.mean() / 1000.0, 0.0, 5000.0);
    }

    println!("\n## Legacy by position (whole careers, autopilot)");
    {
        // 8 careers per position by default (`careers / 25`; 4 before FOO-10 review 2,
        // and 4 in CI with `--careers 100`).
        let n = (careers / 25).max(4);
        let mut by_pos: Vec<(Position, f64)> = Vec::new();
        for pos in [Position::St, Position::Cm, Position::Cb, Position::Gk] {
            let mut legacy = Acc::default();
            let (mut apps, mut seasons_n, mut saves, mut cs, mut goals) =
                (0.0f64, 0.0f64, 0.0f64, 0.0f64, 0.0f64);
            for i in 0..n {
                let mut e = new_engine(seed.wrapping_mul(47).wrapping_add(i), pos);
                for season in 0..30u64 {
                    play_season(&mut e, i as u64 * 10 + season, 5000);
                    let v = e.view().expect("view");
                    if let Some(o) = v
                        .contract
                        .offers
                        .iter()
                        .find(|o| o.status == fl_domain::employment::OfferStatus::Open)
                    {
                        let _ = e.apply(&Command::AnswerOffer {
                            offer: o.id,
                            accept: true,
                        });
                    }
                    let v = e.view().expect("view");
                    let age = v.protagonist.age;
                    if v.retirement.can_retire
                        && (age >= 35
                            || v.retirement.forced
                            || (age >= 33 && v.contract.current.is_none()))
                    {
                        let _ = e.apply(&Command::Retire);
                        break;
                    }
                    let _ = e.apply(&Command::StartNextSeason);
                }
                let st = e.state.as_ref().expect("state");
                let t = &st.career.career_totals;
                apps += t.appearances as f64;
                saves += t.saves as f64;
                cs += t.clean_sheets as f64;
                goals += t.goals as f64;
                seasons_n += st.career.season_history.len() as f64;
                legacy.add(fl_simulation::legacy::legacy_score(st) as f64);
            }
            let k = n as f64;
            println!(
                "  {pos:?}: legacy {:.0} (per career: {:.1} seasons, {:.0} appearances, {:.0} goals, {:.0} saves, {:.0} clean sheets)",
                legacy.mean(), seasons_n / k, apps / k, goals / k, saves / k, cs / k
            );
            by_pos.push((pos, legacy.mean()));
        }
        let striker = by_pos[0].1.max(1.0);
        for (pos, l) in &by_pos[1..] {
            ok &= check(
                &format!("{pos:?} legacy / striker legacy"),
                l / striker,
                0.6,
                1.5,
            );
        }
    }

    println!("\n## World renewal (12 seasons, autopilot)");
    {
        let n = 6u32;
        let mut age = Acc::default();
        let mut squad = Acc::default();
        let mut quick_goals = Acc::default();
        let mut players_end = Acc::default();
        for i in 0..n {
            let mut e = new_engine(seed.wrapping_mul(31).wrapping_add(i), Position::St);
            for season in 0..12u64 {
                play_season(&mut e, i as u64 * 10 + season, 5000);
                let v = e.view().expect("view");
                for l in v
                    .other_leagues
                    .iter()
                    .filter(|l| l.country != v.league.country)
                {
                    let m = l.fixtures.iter().filter(|f| f.result.is_some()).count();
                    if m > 0 {
                        let g: u32 = l
                            .fixtures
                            .iter()
                            .filter_map(|f| f.result.as_ref())
                            .map(|r| (r.home_goals + r.away_goals) as u32)
                            .sum();
                        quick_goals.add(g as f64 / m as f64);
                    }
                }
                if season < 11 {
                    let _ = e.apply(&Command::StartNextSeason);
                }
            }
            let s = e.state.as_ref().expect("state");
            for c in &s.clubs {
                if fl_simulation::pyramid::division_of(s, c.id).is_none() {
                    continue;
                }
                squad.add(c.squad.len() as f64);
                for id in &c.squad {
                    age.add(s.players[id].age as f64);
                }
            }
            players_end.add(s.players.len() as f64);
        }
        println!(
            "  players in the save after 12 seasons {:.0}",
            players_end.mean()
        );
        ok &= check(
            "senior squads: players per club after 12 seasons",
            squad.mean(),
            16.5,
            18.5,
        );
        ok &= check(
            "senior squads: average age after 12 seasons",
            age.mean(),
            22.0,
            28.0,
        );
        ok &= check(
            "leagues abroad (statistical level): goals per match",
            quick_goals.mean(),
            2.2,
            3.4,
        );
    }

    println!(
        "\nRESULT: {}",
        if ok {
            "ALL WITHIN TARGETS"
        } else {
            "SOME METRICS OUT OF TARGET"
        }
    );
    if ok {
        0
    } else {
        1
    }
}

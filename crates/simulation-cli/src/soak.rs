//! Acceptance tooling (FOO-14): long-career soak test and demo saves.
//!
//! `soak` plays thousands of whole careers (13 → retirement) on autopilot, for
//! every position, and reports results per position, the average rating
//! trajectory by age, performance figures and any failure. Careers are seeded
//! by their index, so every figure except timings is reproducible whatever the
//! number of threads.
//!
//! `demo-saves` writes reproducible SQLite saves at key ages for human
//! acceptance testing, then reloads them to check they are readable.

use fl_domain::contracts::Command;
use fl_domain::employment::OfferStatus;
use fl_domain::player::Position;
use fl_persistence::SaveStore;
use fl_simulation::autoplay::{default_input, play_season};
use fl_simulation::Engine;
use std::path::Path;
use std::time::Instant;

/// Ages at which the rating trajectory is sampled.
pub const TRAJECTORY_AGES: [u8; 8] = [14, 16, 18, 20, 23, 26, 30, 34];
/// Ages of the demo saves.
pub const DEMO_AGES: [u8; 4] = [13, 18, 26, 34];
const MAX_SEASONS: u64 = 30;

/// Outcome of one whole career.
#[derive(Debug, Clone, PartialEq)]
pub struct CareerOutcome {
    pub position: Position,
    pub retired: bool,
    pub final_age: u8,
    pub seasons: u32,
    pub appearances: u32,
    pub goals: u32,
    pub assists: u32,
    pub legacy: f32,
    pub peak_overall: f32,
    pub peak_age: u8,
    /// Overall rating at the end of the season played at each `TRAJECTORY_AGES` age.
    pub trajectory: [Option<f32>; TRAJECTORY_AGES.len()],
    pub save_bytes: usize,
    /// Set when the engine refused a command or a season did not complete.
    pub failure: Option<String>,
    /// Wall-clock time (not reproducible).
    pub millis: f64,
}

fn new_engine(seed: u32, pos: Position) -> Result<Engine, String> {
    let mut e = Engine::new();
    e.apply(&Command::NewCareer {
        input: default_input(seed, pos),
    })
    .map_err(|err| format!("new career: {err:?}"))?;
    Ok(e)
}

/// Accepts the first open contract offer, as the balance-report autopilot does.
fn accept_open_offer(e: &mut Engine) {
    let offer = e.view().and_then(|v| {
        v.contract
            .offers
            .iter()
            .find(|o| o.status == OfferStatus::Open)
            .map(|o| o.id)
    });
    if let Some(offer) = offer {
        let _ = e.apply(&Command::AnswerOffer {
            offer,
            accept: true,
        });
    }
}

/// Autopilot retirement rule shared with `balance-report`: at 35, when
/// forced, or from 33 without a contract.
fn should_retire(e: &Engine) -> bool {
    let Some(v) = e.view() else {
        return false;
    };
    let age = v.protagonist.age;
    v.retirement.can_retire
        && (age >= 35 || v.retirement.forced || (age >= 33 && v.contract.current.is_none()))
}

/// Plays one whole career on autopilot. `stop_at_age` ends it early (demo saves).
fn play_career(
    seed: u32,
    pos: Position,
    stop_at_age: Option<u8>,
) -> (Option<Engine>, CareerOutcome) {
    let t0 = Instant::now();
    let mut out = CareerOutcome {
        position: pos,
        retired: false,
        final_age: 0,
        seasons: 0,
        appearances: 0,
        goals: 0,
        assists: 0,
        legacy: 0.0,
        peak_overall: 0.0,
        peak_age: 0,
        trajectory: [None; TRAJECTORY_AGES.len()],
        save_bytes: 0,
        failure: None,
        millis: 0.0,
    };
    let mut e = match new_engine(seed, pos) {
        Ok(e) => e,
        Err(f) => {
            out.failure = Some(f);
            return (None, out);
        }
    };
    if stop_at_age.is_some_and(|a| e.view().map(|v| v.protagonist.age >= a).unwrap_or(false)) {
        out.final_age = e.view().map(|v| v.protagonist.age).unwrap_or(0);
        return (Some(e), out);
    }
    for season in 0..MAX_SEASONS {
        play_season(&mut e, seed as u64 * 100 + season, 5000);
        let v = match e.view() {
            Some(v) => v,
            None => {
                out.failure = Some(format!("no view after season {season}"));
                break;
            }
        };
        if v.season_summary.is_none() {
            out.failure = Some(format!(
                "season {season} did not complete (age {})",
                v.protagonist.age
            ));
            break;
        }
        let (age, overall) = (v.protagonist.age, v.protagonist.overall);
        if let Some(i) = TRAJECTORY_AGES.iter().position(|a| *a == age) {
            out.trajectory[i] = Some(overall);
        }
        if overall > out.peak_overall {
            out.peak_overall = overall;
            out.peak_age = age;
        }
        accept_open_offer(&mut e);
        if should_retire(&e) {
            if let Err(err) = e.apply(&Command::Retire) {
                out.failure = Some(format!("retire at {age}: {err:?}"));
            }
            break;
        }
        if let Err(err) = e.apply(&Command::StartNextSeason) {
            out.failure = Some(format!("next season at {age}: {err:?}"));
            break;
        }
        if stop_at_age.is_some_and(|a| age + 1 >= a) {
            break;
        }
    }
    if let Some(s) = e.state.as_ref() {
        out.retired = s.career.retired_season.is_some();
        out.final_age = s.protagonist().age;
        out.seasons = s.career.season_history.len() as u32;
        let t = &s.career.career_totals;
        out.appearances = t.appearances;
        out.goals = t.goals;
        out.assists = t.assists;
        out.legacy = fl_simulation::legacy::legacy_score(s);
        out.save_bytes = serde_json::to_vec(s).map(|b| b.len()).unwrap_or(0);
    }
    if stop_at_age.is_none() && out.failure.is_none() && !out.retired {
        out.failure = Some(format!("not retired after {MAX_SEASONS} seasons"));
    }
    out.millis = t0.elapsed().as_secs_f64() * 1000.0;
    (Some(e), out)
}

/// Seed of career `i` in a soak run. Positions rotate so each gets the same share.
fn career_plan(seed: u32, i: u32) -> (u32, Position) {
    let pos = Position::ALL[i as usize % Position::ALL.len()];
    (seed.wrapping_mul(1_000_003).wrapping_add(i), pos)
}

/// Runs `careers` whole careers on `threads` threads; results are in index order.
pub fn run_soak(careers: u32, seed: u32, threads: usize) -> Vec<CareerOutcome> {
    let threads = threads.max(1);
    let mut results: Vec<Option<CareerOutcome>> = vec![None; careers as usize];
    std::thread::scope(|scope| {
        let chunks: Vec<_> = results
            .chunks_mut((careers as usize).div_ceil(threads).max(1))
            .enumerate()
            .map(|(c, chunk)| {
                let base = c * (careers as usize).div_ceil(threads).max(1);
                scope.spawn(move || {
                    for (k, slot) in chunk.iter_mut().enumerate() {
                        let (s, pos) = career_plan(seed, (base + k) as u32);
                        let r = std::panic::catch_unwind(|| play_career(s, pos, None).1);
                        *slot = Some(r.unwrap_or_else(|_| CareerOutcome {
                            position: pos,
                            retired: false,
                            final_age: 0,
                            seasons: 0,
                            appearances: 0,
                            goals: 0,
                            assists: 0,
                            legacy: 0.0,
                            peak_overall: 0.0,
                            peak_age: 0,
                            trajectory: [None; TRAJECTORY_AGES.len()],
                            save_bytes: 0,
                            failure: Some(format!("panic (seed {s})")),
                            millis: 0.0,
                        }));
                    }
                })
            })
            .collect();
        for h in chunks {
            h.join().expect("soak thread");
        }
    });
    results.into_iter().map(|r| r.expect("result")).collect()
}

fn mean(xs: impl Iterator<Item = f64>) -> f64 {
    let (n, s) = xs.fold((0.0, 0.0), |(n, s), x| (n + 1.0, s + x));
    if n == 0.0 {
        0.0
    } else {
        s / n
    }
}

/// Markdown report. Returns (report, number of failed careers).
pub fn report(
    results: &[CareerOutcome],
    seed: u32,
    threads: usize,
    wall_s: f64,
) -> (String, usize) {
    use std::fmt::Write;
    let mut r = String::new();
    let failed: Vec<_> = results.iter().filter(|o| o.failure.is_some()).collect();
    let _ = writeln!(
        r,
        "# Soak report (seed {seed}, {} careers, {threads} threads)\n",
        results.len()
    );
    let _ = writeln!(r, "## Results by position\n");
    let _ = writeln!(
        r,
        "| Position | Careers | Retired | Failures | Retirement age | Seasons | Apps | Goals | Assists | Goals/app | Legacy | Peak overall | Peak age |"
    );
    let _ = writeln!(r, "|---|---|---|---|---|---|---|---|---|---|---|---|---|");
    for pos in Position::ALL {
        let g: Vec<_> = results.iter().filter(|o| o.position == pos).collect();
        if g.is_empty() {
            continue;
        }
        let ok: Vec<_> = g.iter().filter(|o| o.failure.is_none()).collect();
        let m = |f: &dyn Fn(&CareerOutcome) -> f64| mean(ok.iter().map(|o| f(o)));
        let (amin, amax) = ok.iter().fold((u8::MAX, 0u8), |(lo, hi), o| {
            (lo.min(o.final_age), hi.max(o.final_age))
        });
        let _ = writeln!(
            r,
            "| {pos:?} | {} | {} | {} | {:.1} ({}–{}) | {:.1} | {:.0} | {:.0} | {:.0} | {:.2} | {:.0} | {:.1} | {:.1} |",
            g.len(),
            g.iter().filter(|o| o.retired).count(),
            g.len() - ok.len(),
            m(&|o| o.final_age as f64),
            if ok.is_empty() { 0 } else { amin },
            amax,
            m(&|o| o.seasons as f64),
            m(&|o| o.appearances as f64),
            m(&|o| o.goals as f64),
            m(&|o| o.assists as f64),
            m(&|o| o.goals as f64 / o.appearances.max(1) as f64),
            m(&|o| o.legacy as f64),
            m(&|o| o.peak_overall as f64),
            m(&|o| o.peak_age as f64),
        );
    }
    let _ = writeln!(r, "\n## Average overall rating by age (end of season)\n");
    let mut head = String::from("| Position |");
    let mut sep = String::from("|---|");
    for a in TRAJECTORY_AGES {
        let _ = write!(head, " {a} |");
        sep.push_str("---|");
    }
    let _ = writeln!(r, "{head}\n{sep}");
    for pos in Position::ALL {
        let g: Vec<_> = results
            .iter()
            .filter(|o| o.position == pos && o.failure.is_none())
            .collect();
        if g.is_empty() {
            continue;
        }
        let mut line = format!("| {pos:?} |");
        for i in 0..TRAJECTORY_AGES.len() {
            let v: Vec<f64> = g
                .iter()
                .filter_map(|o| o.trajectory[i])
                .map(f64::from)
                .collect();
            if v.is_empty() {
                line.push_str(" — |");
            } else {
                let _ = write!(line, " {:.1} |", mean(v.iter().copied()));
            }
        }
        let _ = writeln!(r, "{line}");
    }
    let seasons: u64 = results.iter().map(|o| o.seasons as u64).sum();
    let cpu_ms: f64 = results.iter().map(|o| o.millis).sum();
    let mut sizes: Vec<usize> = results.iter().map(|o| o.save_bytes).collect();
    sizes.sort_unstable();
    let p = |q: f64| {
        sizes
            .get(((sizes.len() as f64 - 1.0) * q).round() as usize)
            .copied()
            .unwrap_or(0)
    };
    let _ = writeln!(r, "\n## Performance (wall clock, not reproducible)\n");
    let _ = writeln!(
        r,
        "- Total: {wall_s:.1} s wall clock, {seasons} seasons simulated"
    );
    let _ = writeln!(
        r,
        "- CPU time per season: {:.1} ms · per career: {:.0} ms",
        cpu_ms / seasons.max(1) as f64,
        cpu_ms / results.len().max(1) as f64
    );
    let _ = writeln!(
        r,
        "- Save size at retirement (JSON): median {:.0} kB · p95 {:.0} kB · max {:.0} kB",
        p(0.5) as f64 / 1000.0,
        p(0.95) as f64 / 1000.0,
        p(1.0) as f64 / 1000.0
    );
    let _ = writeln!(r, "\n## Failures: {}\n", failed.len());
    for o in failed.iter().take(20) {
        let _ = writeln!(
            r,
            "- {:?}: {}",
            o.position,
            o.failure.as_deref().unwrap_or("")
        );
    }
    let _ = writeln!(
        r,
        "\nRESULT: {}",
        if failed.is_empty() {
            "ALL CAREERS COMPLETED"
        } else {
            "SOME CAREERS FAILED"
        }
    );
    (r, failed.len())
}

pub fn cmd_soak(careers: u32, seed: u32, threads: usize) -> i32 {
    let t0 = Instant::now();
    let results = run_soak(careers, seed, threads);
    let (text, failed) = report(&results, seed, threads, t0.elapsed().as_secs_f64());
    print!("{text}");
    i32::from(failed > 0)
}

/// Writes one save per `DEMO_AGES` age (slots `demo-13`, `demo-18`…) and
/// reloads each one. Returns the slot names and ages actually saved.
pub fn write_demo_saves(db: &Path, seed: u32) -> Result<Vec<(String, u8)>, String> {
    let mut store = SaveStore::open(db).map_err(|e| format!("open {}: {e:?}", db.display()))?;
    let mut saved = Vec::new();
    for age in DEMO_AGES {
        let (engine, out) = play_career(seed, Position::St, Some(age));
        if let Some(f) = out.failure {
            return Err(format!("demo career to {age}: {f}"));
        }
        let state = engine
            .and_then(|e| e.state)
            .ok_or_else(|| format!("no state at {age}"))?;
        let real_age = state.protagonist().age;
        let slot = format!("demo-{age}");
        let label = format!("Démo — {real_age} ans (seed {seed})");
        store
            .save(&slot, &label, &state)
            .map_err(|e| format!("save {slot}: {e:?}"))?;
        let back = store
            .load(&slot)
            .map_err(|e| format!("reload {slot}: {e:?}"))?;
        if back.protagonist().age != real_age {
            return Err(format!("{slot}: reloaded age differs"));
        }
        saved.push((slot, real_age));
    }
    if !store.integrity_check().map_err(|e| format!("{e:?}"))? {
        return Err("integrity check failed".into());
    }
    Ok(saved)
}

pub fn cmd_demo_saves(db: &str, seed: u32) -> i32 {
    match write_demo_saves(Path::new(db), seed) {
        Ok(saved) => {
            for (slot, age) in saved {
                println!("OK — {slot}: age {age} (seed {seed}) in {db}");
            }
            0
        }
        Err(e) => {
            eprintln!("ERROR: {e}");
            1
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strip_time(mut v: Vec<CareerOutcome>) -> Vec<CareerOutcome> {
        v.iter_mut().for_each(|o| o.millis = 0.0);
        v
    }

    #[test]
    fn soak_careers_reach_retirement_for_every_position() {
        let r = run_soak(Position::ALL.len() as u32, 3, 4);
        assert_eq!(r.len(), Position::ALL.len());
        for o in &r {
            assert!(o.failure.is_none(), "{:?}: {:?}", o.position, o.failure);
            assert!(o.retired, "{:?} not retired", o.position);
            assert!((30..=40).contains(&o.final_age), "{o:?}");
            assert!(o.seasons >= 15, "{o:?}");
            assert!(
                o.trajectory[0].is_some() && o.trajectory[5].is_some(),
                "{o:?}"
            );
        }
        let (text, failed) = report(&r, 3, 4, 0.0);
        assert_eq!(failed, 0);
        assert!(text.contains("ALL CAREERS COMPLETED"));
        assert!(text.contains("| Gk |") && text.contains("| St |"));
    }

    #[test]
    fn soak_results_do_not_depend_on_thread_count() {
        let a = strip_time(run_soak(2, 11, 1));
        let b = strip_time(run_soak(2, 11, 2));
        assert_eq!(a, b);
    }

    #[test]
    fn demo_saves_are_written_and_reloadable() {
        let dir = std::env::temp_dir().join(format!("fl-demo-saves-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let db = dir.join("demo.sqlite");
        let saved = write_demo_saves(&db, 7).expect("demo saves");
        let ages: Vec<u8> = saved.iter().map(|(_, a)| *a).collect();
        assert_eq!(ages.len(), DEMO_AGES.len());
        for (want, got) in DEMO_AGES.iter().zip(&ages) {
            assert!(got >= want && *got <= want + 1, "wanted {want}, got {got}");
        }
        let store = SaveStore::open(&db).unwrap();
        assert_eq!(store.list().unwrap().len(), DEMO_AGES.len());
        std::fs::remove_dir_all(&dir).ok();
    }
}

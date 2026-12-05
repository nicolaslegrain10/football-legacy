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
use fl_domain::player::Position;
use fl_persistence::SaveStore;
use fl_simulation::autoplay::{default_input, play_whole_career};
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
    /// First age within one point of the best rating (same definition as `balance-report`).
    pub plateau_age: u8,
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

impl CareerOutcome {
    fn empty(position: Position) -> Self {
        CareerOutcome {
            position,
            retired: false,
            final_age: 0,
            seasons: 0,
            appearances: 0,
            goals: 0,
            assists: 0,
            legacy: 0.0,
            peak_overall: 0.0,
            plateau_age: 0,
            trajectory: [None; TRAJECTORY_AGES.len()],
            save_bytes: 0,
            failure: None,
            millis: 0.0,
        }
    }
}

/// Identifies a career in failure messages so that it can be replayed.
fn career_label(index: u32, seed: u32, pos: Position) -> String {
    format!("career #{index} (seed {seed}, {pos:?})")
}

/// Plays one career on autopilot, 13 → retirement (or to `stop_at_age`, used
/// by tests to keep careers short). Never panics on engine errors: they end up
/// in `failure`, prefixed with the career label.
fn play_career(
    index: u32,
    seed: u32,
    pos: Position,
    max_seasons: u64,
    stop_at_age: Option<u8>,
) -> CareerOutcome {
    let t0 = Instant::now();
    let label = career_label(index, seed, pos);
    let mut out = CareerOutcome::empty(pos);
    let mut e = match new_engine(seed, pos) {
        Ok(e) => e,
        Err(f) => {
            out.failure = Some(format!("{label}: {f}"));
            return out;
        }
    };
    let mut by_age: Vec<(u8, f32)> = Vec::new();
    let run = play_whole_career(
        &mut e,
        |n| seed as u64 * 100 + n,
        max_seasons,
        stop_at_age,
        |e| {
            if let Some(v) = e.view() {
                let (age, overall) = (v.protagonist.age, v.protagonist.overall);
                if let Some(i) = TRAJECTORY_AGES.iter().position(|a| *a == age) {
                    out.trajectory[i] = Some(overall);
                }
                by_age.push((age, overall));
            }
        },
    );
    match run {
        Ok(r) => out.retired = r.retired,
        Err(f) => out.failure = Some(format!("{label}: {f}")),
    }
    // Start of the plateau, as in `balance-report`: first age within one
    // point of the best level.
    out.peak_overall = by_age.iter().fold(0.0, |m, (_, o)| o.max(m));
    out.plateau_age = by_age
        .iter()
        .find(|(_, o)| *o >= out.peak_overall - 1.0)
        .map_or(0, |(a, _)| *a);
    if let Some(s) = e.state.as_ref() {
        out.retired = s.career.retired_season.is_some();
        out.final_age = s.protagonist().age;
        out.seasons = s.career.season_history.len() as u32;
        let t = &s.career.career_totals;
        out.appearances = t.appearances;
        out.goals = t.goals;
        out.assists = t.assists;
        out.legacy = fl_simulation::legacy::legacy_score(s);
        match serde_json::to_vec(s) {
            Ok(b) => out.save_bytes = b.len(),
            Err(err) if out.failure.is_none() => {
                out.failure = Some(format!("{label}: serialize save: {err}"));
            }
            Err(_) => {}
        }
    }
    if stop_at_age.is_none() && out.failure.is_none() && !out.retired {
        out.failure = Some(format!("{label}: not retired after {max_seasons} seasons"));
    }
    out.millis = t0.elapsed().as_secs_f64() * 1000.0;
    out
}

/// Runs `f`, turning a panic into a failed outcome that names the career.
fn guarded(
    index: u32,
    seed: u32,
    pos: Position,
    f: impl FnOnce() -> CareerOutcome + std::panic::UnwindSafe,
) -> CareerOutcome {
    std::panic::catch_unwind(f).unwrap_or_else(|_| {
        let mut o = CareerOutcome::empty(pos);
        o.failure = Some(format!("{}: panic", career_label(index, seed, pos)));
        o
    })
}

/// Seed of career `i` in a soak run. Positions rotate so each gets the same share.
fn career_plan(seed: u32, i: u32) -> (u32, Position) {
    let pos = Position::ALL[i as usize % Position::ALL.len()];
    (seed.wrapping_mul(1_000_003).wrapping_add(i), pos)
}

/// Runs `careers` whole careers on `threads` threads; results are in index order.
pub fn run_soak(careers: u32, seed: u32, threads: usize) -> Vec<CareerOutcome> {
    run_soak_with(careers, seed, threads, MAX_SEASONS, None)
}

fn run_soak_with(
    careers: u32,
    seed: u32,
    threads: usize,
    max_seasons: u64,
    stop_at_age: Option<u8>,
) -> Vec<CareerOutcome> {
    let threads = threads.max(1);
    let per_thread = (careers as usize).div_ceil(threads).max(1);
    let mut results: Vec<Option<CareerOutcome>> = vec![None; careers as usize];
    std::thread::scope(|scope| {
        let handles: Vec<_> = results
            .chunks_mut(per_thread)
            .enumerate()
            .map(|(c, chunk)| {
                scope.spawn(move || {
                    for (k, slot) in chunk.iter_mut().enumerate() {
                        let i = (c * per_thread + k) as u32;
                        let (s, pos) = career_plan(seed, i);
                        *slot = Some(guarded(i, s, pos, || {
                            play_career(i, s, pos, max_seasons, stop_at_age)
                        }));
                    }
                })
            })
            .collect();
        for h in handles {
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
        "| Position | Careers | Retired | Failures | Retirement age | Seasons | Apps | Goals | Assists | Goals/app | Legacy | Peak overall | Plateau start age |"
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
            m(&|o| o.plateau_age as f64),
        );
    }
    let _ = writeln!(
        r,
        "\nPlateau start age: first age within one point of the career's best rating (same definition as `balance-report`)."
    );
    let _ = writeln!(
        r,
        "\n## Average overall rating by age (end of season)\n\nEach cell is the mean over the careers that reached that age, with their number in parentheses: the sample shrinks with age (survivors), so compare cells only with their headcount in view.\n"
    );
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
                let _ = write!(line, " {:.1} (n={}) |", mean(v.iter().copied()), v.len());
            }
        }
        let _ = writeln!(r, "{line}");
    }
    let seasons: u64 = results.iter().map(|o| o.seasons as u64).sum();
    let busy_ms: f64 = results.iter().map(|o| o.millis).sum();
    // Sizes of the careers that completed: a failed career has no meaningful save.
    let mut sizes: Vec<usize> = results
        .iter()
        .filter(|o| o.failure.is_none())
        .map(|o| o.save_bytes)
        .collect();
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
        "- Wall-clock time per season: {:.1} ms · per career: {:.0} ms (measured inside each of the {threads} threads, so inflated by contention: not CPU time)",
        busy_ms / seasons.max(1) as f64,
        busy_ms / results.len().max(1) as f64
    );
    let _ = writeln!(
        r,
        "- Save size at retirement (JSON, completed careers): median {:.0} kB · p95 {:.0} kB · max {:.0} kB",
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

/// Report text and process exit code (0 all good, 1 a career failed).
fn finish(results: &[CareerOutcome], seed: u32, threads: usize, wall_s: f64) -> (String, i32) {
    let (text, failed) = report(results, seed, threads, wall_s);
    (text, i32::from(failed > 0))
}

pub fn cmd_soak(careers: u32, seed: u32, threads: usize) -> i32 {
    if careers == 0 {
        eprintln!("ERROR: --careers must be at least 1");
        return 2;
    }
    let t0 = Instant::now();
    let results = run_soak(careers, seed, threads);
    let (text, code) = finish(&results, seed, threads, t0.elapsed().as_secs_f64());
    print!("{text}");
    code
}

/// Writes one save per age (slots `demo-13`, `demo-18`…) from a **single**
/// career, and reloads each one, checking age and full state. Retirement is
/// never applied before the last age; a save at the wrong age is an error.
/// Returns the slot names and ages saved.
pub fn write_demo_saves_at(db: &Path, seed: u32, ages: &[u8]) -> Result<Vec<(String, u8)>, String> {
    let mut store = SaveStore::open(db).map_err(|e| format!("open {}: {e:?}", db.display()))?;
    let mut engine = new_engine(seed, Position::St)?;
    let mut saved = Vec::new();
    for &age in ages {
        play_whole_career(
            &mut engine,
            |n| seed as u64 * 100 + n,
            MAX_SEASONS,
            Some(age),
            |_| {},
        )
        .map_err(|f| format!("demo career to {age} (seed {seed}): {f}"))?;
        let state = engine
            .state
            .as_ref()
            .ok_or_else(|| format!("no state at {age}"))?;
        let real_age = state.protagonist().age;
        if real_age != age {
            return Err(format!(
                "demo career (seed {seed}) reached age {real_age} instead of {age}"
            ));
        }
        let slot = format!("demo-{age}");
        let label = format!("{slot} · {real_age} · seed {seed}");
        store
            .save(&slot, &label, state)
            .map_err(|e| format!("save {slot}: {e:?}"))?;
        let back = store
            .load(&slot)
            .map_err(|e| format!("reload {slot}: {e:?}"))?;
        if &back != state {
            return Err(format!("{slot}: reloaded state differs from the saved one"));
        }
        saved.push((slot, real_age));
    }
    if !store.integrity_check().map_err(|e| format!("{e:?}"))? {
        return Err("integrity check failed".into());
    }
    Ok(saved)
}

pub fn write_demo_saves(db: &Path, seed: u32) -> Result<Vec<(String, u8)>, String> {
    write_demo_saves_at(db, seed, &DEMO_AGES)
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

    fn outcome(pos: Position, age: u8, bytes: usize, failure: Option<&str>) -> CareerOutcome {
        let mut o = CareerOutcome::empty(pos);
        o.retired = failure.is_none();
        o.final_age = age;
        o.seasons = age.saturating_sub(13) as u32;
        o.save_bytes = bytes;
        o.peak_overall = 60.0;
        o.plateau_age = 27;
        o.trajectory[0] = Some(40.0);
        o.failure = failure.map(str::to_owned);
        o
    }

    struct TempDir(std::path::PathBuf);
    impl TempDir {
        fn new(tag: &str) -> Self {
            let dir = std::env::temp_dir().join(format!("fl-{tag}-{}", std::process::id()));
            std::fs::create_dir_all(&dir).unwrap();
            TempDir(dir)
        }
    }
    impl Drop for TempDir {
        fn drop(&mut self) {
            std::fs::remove_dir_all(&self.0).ok();
        }
    }

    // --- failure path of the report and of the exit code ---

    #[test]
    fn a_failed_career_is_reported_and_makes_the_exit_code_one() {
        let results = vec![
            outcome(Position::St, 34, 1_000_000, None),
            outcome(Position::St, 36, 3_000_000, None),
            outcome(Position::St, 0, 0, Some("career #2 (seed 9, St): boom")),
        ];
        let (text, code) = finish(&results, 5, 2, 1.0);
        assert_eq!(code, 1);
        assert!(text.contains("## Failures: 1"), "{text}");
        assert!(
            text.contains("- St: career #2 (seed 9, St): boom"),
            "{text}"
        );
        assert!(text.contains("RESULT: SOME CAREERS FAILED"), "{text}");
        // 3 careers, 2 retired, 1 failure; the means exclude the failed career.
        assert!(
            text.contains("| St | 3 | 2 | 1 | 35.0 (34–36) | 22.0 |"),
            "{text}"
        );
        // Save sizes ignore the failed career (size 0): sizes are {1 MB, 3 MB}.
        assert!(
            text.contains("median 3000 kB · p95 3000 kB · max 3000 kB"),
            "{text}"
        );
        // Trajectory cell shows its headcount (2 careers, not 3).
        assert!(text.contains("40.0 (n=2)"), "{text}");
    }

    #[test]
    fn a_clean_run_exits_zero() {
        let results = vec![outcome(Position::Gk, 35, 1_000_000, None)];
        let (text, code) = finish(&results, 1, 1, 0.5);
        assert_eq!(code, 0);
        assert!(text.contains("RESULT: ALL CAREERS COMPLETED"), "{text}");
    }

    #[test]
    fn zero_careers_is_refused() {
        assert_eq!(cmd_soak(0, 1, 1), 2);
    }

    #[test]
    fn a_career_that_never_retires_fails_with_its_seed_and_index() {
        let o = play_career(3, 77, Position::Cm, 1, None);
        let f = o.failure.expect("must fail");
        assert!(
            f.contains("career #3 (seed 77, Cm)") && f.contains("not retired after 1 seasons"),
            "{f}"
        );
        assert!(!o.retired);
    }

    #[test]
    fn a_panic_becomes_a_failure_naming_the_career() {
        let o = guarded(4, 12, Position::Gk, || panic!("boom"));
        assert_eq!(o.failure.as_deref(), Some("career #4 (seed 12, Gk): panic"));
        assert_eq!(o.save_bytes, 0);
    }

    // --- soak runs (truncated careers: fast) ---

    #[test]
    fn truncated_soak_covers_every_position_whatever_the_thread_count() {
        let n = Position::ALL.len() as u32;
        let a = run_soak_with(n, 3, 4, MAX_SEASONS, Some(15));
        for (o, pos) in a.iter().zip(Position::ALL) {
            assert!(o.failure.is_none(), "{:?}: {:?}", o.position, o.failure);
            assert_eq!(o.position, pos);
            assert_eq!(o.final_age, 15, "{o:?}");
            assert!(!o.retired && o.trajectory[0].is_some(), "{o:?}");
        }
        let (text, failed) = report(&a, 3, 4, 0.0);
        assert_eq!(failed, 0);
        assert!(text.contains("| Gk |") && text.contains("| St |"));
        // Uneven split (3 threads for 8 careers) and more threads than careers.
        let a = strip_time(a);
        assert_eq!(a, strip_time(run_soak_with(n, 3, 3, MAX_SEASONS, Some(15))));
        assert_eq!(
            a,
            strip_time(run_soak_with(n, 3, 11, MAX_SEASONS, Some(15)))
        );
    }

    // --- demo saves ---

    #[test]
    fn demo_saves_hit_the_exact_ages_with_a_neutral_label() {
        let dir = TempDir::new("demo-short");
        let db = dir.0.join("demo.sqlite");
        let ages = [13, 14, 15];
        let saved = write_demo_saves_at(&db, 7, &ages).expect("demo saves");
        let got: Vec<u8> = saved.iter().map(|(_, a)| *a).collect();
        assert_eq!(got, ages);
        let store = SaveStore::open(&db).unwrap();
        let list = store.list().unwrap();
        assert_eq!(list.len(), ages.len());
        for s in &list {
            assert!(
                s.label.starts_with("demo-") && s.label.ends_with("seed 7"),
                "{s:?}"
            );
        }
    }

    // --- full careers: slow in debug, run by the dedicated CI `soak` job
    //     (`cargo test --release -p fl-simulation-cli -- --ignored`) ---

    #[test]
    #[ignore = "whole careers: run in the CI soak job, in release"]
    fn full_careers_retire_and_are_reproducible_across_thread_counts() {
        let n = Position::ALL.len() as u32;
        let a = run_soak(n, 3, 4);
        for o in &a {
            assert!(o.failure.is_none(), "{:?}: {:?}", o.position, o.failure);
            assert!(o.retired, "{:?} not retired", o.position);
            assert!((30..=40).contains(&o.final_age), "{o:?}");
            assert!(o.seasons >= 15, "{o:?}");
            assert!(
                o.trajectory[0].is_some() && o.trajectory[5].is_some(),
                "{o:?}"
            );
        }
        assert_eq!(strip_time(a), strip_time(run_soak(n, 3, 3)));
    }

    #[test]
    #[ignore = "whole careers: run in the CI soak job, in release"]
    fn demo_saves_reach_the_exact_ages_for_seeds_7_and_4() {
        // Seed 4 used to retire at 33 (no contract) and silently wrote an
        // age-33 save as `demo-34`.
        for seed in [7, 4] {
            let dir = TempDir::new(&format!("demo-full-{seed}"));
            let db = dir.0.join("demo.sqlite");
            let saved = write_demo_saves(&db, seed).expect("demo saves");
            let got: Vec<u8> = saved.iter().map(|(_, a)| *a).collect();
            assert_eq!(got, DEMO_AGES, "seed {seed}");
            let store = SaveStore::open(&db).unwrap();
            assert_eq!(store.list().unwrap().len(), DEMO_AGES.len());
        }
    }
}

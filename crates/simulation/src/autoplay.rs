//! Headless "autopilot" used by the CLI, balancing reports and tests.
//! Drives an `Engine` with plausible player decisions.

use crate::game::Engine;
use crate::rng::Rng;
use fl_domain::career::*;
use fl_domain::contracts::{Command, Phase};
use fl_domain::employment::OfferStatus;
use fl_domain::player::{Archetype, Foot, Position};

pub fn default_input(seed: u32, position: Position) -> NewCareerInput {
    let archetype = match position {
        Position::St => Archetype::InstinctiveScorer,
        Position::W => Archetype::TechnicalWinger,
        Position::Am => Archetype::Playmaker,
        Position::Cm => Archetype::BoxToBox,
        Position::Dm => Archetype::BallWinner,
        Position::Cb => Archetype::Stopper,
        Position::Fb => Archetype::AttackingFullback,
        Position::Gk => Archetype::ShotStopper,
    };
    NewCareerInput {
        first_name: "Alex".into(),
        last_name: "Moreau".into(),
        nationality: "FRA".into(),
        hometown: "Bellerive".into(),
        position,
        secondary_position: None,
        foot: Foot::Right,
        shirt_number: 9,
        archetype,
        family_background: FamilyBackground::Supportive,
        favourite_club: "US Bellerive".into(),
        ambition: Ambition::BecomeLegend,
        seed,
        settings: Settings {
            auto_qte: true,
            ..Settings::default()
        },
    }
}

/// Plays until the end of the current season (or `max_steps`). Returns the
/// number of commands applied.
pub fn play_season(e: &mut Engine, seed: u64, max_steps: usize) -> usize {
    let mut rng = Rng::stream(seed, "autopilot", &[]);
    let focuses = [
        TrainingFocus::Finishing,
        TrainingFocus::Technique,
        TrainingFocus::Physical,
        TrainingFocus::Playmaking,
        TrainingFocus::Mental,
    ];
    let mut steps = 0;
    while steps < max_steps {
        let Some(v) = e.view() else { break };
        let cmd = match v.phase {
            Phase::Title | Phase::SeasonEnd | Phase::Retired => break,
            Phase::Week => {
                if let Some(ev) = &v.pending_event {
                    let avail: Vec<_> = ev.choices.iter().filter(|c| c.available).collect();
                    let c = rng
                        .pick(&avail)
                        .map(|c| c.id.clone())
                        .unwrap_or_else(|| ev.choices[0].id.clone());
                    Command::ResolveEvent { choice: c }
                } else if v.protagonist.state.fatigue > 60.0
                    && v.plan.focus != TrainingFocus::Recovery
                {
                    Command::SetWeekPlan {
                        plan: WeekPlan {
                            focus: TrainingFocus::Recovery,
                            intensity: Intensity::Light,
                            extra: ExtraActivity::Rest,
                        },
                    }
                } else if v.protagonist.state.fatigue <= 60.0
                    && v.plan.focus == TrainingFocus::Recovery
                    || steps == 0
                {
                    Command::SetWeekPlan {
                        plan: WeekPlan {
                            focus: *rng.pick(&focuses).expect("non-empty"),
                            intensity: Intensity::Normal,
                            extra: if v.protagonist.school < 50.0 {
                                ExtraActivity::Study
                            } else {
                                ExtraActivity::ExtraSession
                            },
                        },
                    }
                } else {
                    Command::AdvanceWeek
                }
            }
            Phase::PreMatch => Command::StartMatch,
            Phase::Match => Command::MatchSimulateRest,
            Phase::PostMatch => Command::FinishMatch,
        };
        if e.apply(&cmd).is_err() {
            // Fall back to advancing; should not happen in a healthy engine.
            if e.apply(&Command::AdvanceWeek).is_err() {
                break;
            }
        }
        steps += 1;
    }
    steps
}

/// Autopilot retirement rule: retire at 35, when forced, or from 33 without
/// a contract (and only when the engine allows it).
pub fn should_retire(e: &Engine) -> bool {
    let Some(v) = e.view() else {
        return false;
    };
    let age = v.protagonist.age;
    v.retirement.can_retire
        && (age >= 35 || v.retirement.forced || (age >= 33 && v.contract.current.is_none()))
}

/// Accepts the first open contract offer, if any. Returns whether one was
/// accepted; an engine refusal is an error.
pub fn accept_first_open_offer(e: &mut Engine) -> Result<bool, String> {
    let offer = e.view().and_then(|v| {
        v.contract
            .offers
            .iter()
            .find(|o| o.status == OfferStatus::Open)
            .map(|o| o.id)
    });
    let Some(offer) = offer else {
        return Ok(false);
    };
    e.apply(&Command::AnswerOffer {
        offer,
        accept: true,
    })
    .map_err(|err| format!("answer offer {offer:?}: {err:?}"))?;
    Ok(true)
}

/// How a call to [`play_whole_career`] ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CareerRun {
    pub retired: bool,
    /// Seasons played by this call.
    pub seasons: u32,
}

/// Plays seasons on autopilot until retirement, `max_seasons` or, when
/// `stop_at_age` is set, until the protagonist reaches that age. With a
/// target age the retirement rule is **not** applied, so the career cannot
/// end before the target. The call can be repeated on the same engine to
/// reach successive ages. `season_seed(n)` seeds season `n` of the career;
/// `on_season_end` sees the engine at the end of each completed season,
/// before any contract or retirement decision.
pub fn play_whole_career(
    e: &mut Engine,
    season_seed: impl Fn(u64) -> u64,
    max_seasons: u64,
    stop_at_age: Option<u8>,
    mut on_season_end: impl FnMut(&Engine),
) -> Result<CareerRun, String> {
    let age_of = |e: &Engine| e.view().map(|v| v.protagonist.age);
    let reached = |e: &Engine| stop_at_age.is_some_and(|a| age_of(e).is_some_and(|x| x >= a));
    let first = e
        .state
        .as_ref()
        .map_or(0, |s| s.career.season_history.len() as u64);
    let mut run = CareerRun {
        retired: false,
        seasons: 0,
    };
    if reached(e) {
        return Ok(run);
    }
    for season in 0..max_seasons {
        play_season(e, season_seed(first + season), 5000);
        let v = e
            .view()
            .ok_or_else(|| format!("no view after season {season}"))?;
        if v.season_summary.is_none() {
            return Err(format!(
                "season {season} did not complete (age {})",
                v.protagonist.age
            ));
        }
        let age = v.protagonist.age;
        run.seasons += 1;
        on_season_end(e);
        accept_first_open_offer(e)?;
        if stop_at_age.is_none() && should_retire(e) {
            e.apply(&Command::Retire)
                .map_err(|err| format!("retire at {age}: {err:?}"))?;
            run.retired = true;
            return Ok(run);
        }
        e.apply(&Command::StartNextSeason)
            .map_err(|err| format!("next season at {age}: {err:?}"))?;
        if reached(e) {
            return Ok(run);
        }
    }
    Ok(run)
}

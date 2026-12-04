//! Headless "autopilot" used by the CLI, balancing reports and tests.
//! Drives an `Engine` with plausible player decisions.

use crate::game::Engine;
use crate::rng::Rng;
use fl_domain::career::*;
use fl_domain::contracts::{Command, Phase};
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

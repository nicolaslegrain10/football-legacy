//! Lot 12: national teams, the international window and tournaments.

use fl_domain::contracts::{Command, Phase};
use fl_domain::employment::*;
use fl_domain::player::Position;
use fl_domain::Attributes;
use fl_simulation::autoplay::{default_input, play_season};
use fl_simulation::{international, replay, Engine};

fn engine(seed: u32, nationality: &str) -> Engine {
    let mut input = default_input(seed, Position::St);
    input.nationality = nationality.into();
    let mut e = Engine::new();
    e.apply(&Command::NewCareer { input }).unwrap();
    e
}

/// Character of the given age and level, at the hub of week 1.
fn prepared(seed: u32, nationality: &str, age: u8, level: f32) -> Engine {
    let mut e = engine(seed, nationality);
    let s = e.state.as_mut().unwrap();
    s.narrative.active = None;
    let p = s.protagonist_mut();
    p.age = age;
    p.attributes = Attributes::uniform(level);
    p.state.form = 60.0;
    e
}

/// Advances week by week (playing club matches automatically) until the
/// international window opens or the week passes.
fn to_window(e: &mut Engine) -> bool {
    for _ in 0..30 {
        let v = e.view().unwrap();
        match v.phase {
            Phase::Week => {
                if v.date.week > international::window_week() {
                    return false;
                }
                if let Some(ev) = &v.pending_event {
                    let c = ev.choices.iter().find(|c| c.available).unwrap().id.clone();
                    e.apply(&Command::ResolveEvent { choice: c }).unwrap();
                    continue;
                }
                e.apply(&Command::AdvanceWeek).unwrap();
            }
            Phase::PreMatch => {
                if v.match_team != Some(v.club.id) {
                    return true;
                }
                e.apply(&Command::StartMatch).unwrap();
            }
            Phase::Match => e.apply(&Command::MatchSimulateRest).unwrap(),
            Phase::PostMatch => e.apply(&Command::FinishMatch).unwrap(),
            _ => return false,
        }
    }
    false
}

#[test]
fn a_strong_youngster_is_called_up_and_caps_do_not_count_for_his_club() {
    let mut e = prepared(3, "FRA", 16, 70.0);
    assert!(to_window(&mut e), "called up at the window");
    let v = e.view().unwrap();
    let team = v.match_team.unwrap();
    assert_ne!(team, v.club.id);
    assert_eq!(
        v.next_fixture.as_ref().unwrap().week,
        international::window_week()
    );
    let club_apps = v.protagonist.season.appearances;
    e.apply(&Command::StartMatch).unwrap();
    if e.view().unwrap().phase == Phase::Match {
        e.apply(&Command::MatchSimulateRest).unwrap();
    }
    e.apply(&Command::FinishMatch).unwrap();
    let s = e.state.as_ref().unwrap();
    assert_eq!(s.phase, Phase::Week);
    assert_eq!(s.protagonist().season.appearances, club_apps);
    let caps = &s.career.youth_international_totals;
    assert!(caps.appearances <= 1);
    assert!(s
        .career
        .journal
        .iter()
        .any(|j| j.key == "journal.first_call_up.u17"));
    // Back to the club: no longer in the national squad.
    assert!(!s.club_by_id(team).squad.contains(&s.career.player));
    assert!(s.international.current.is_none());
}

#[test]
fn an_average_youngster_is_not_called_up() {
    let mut e = prepared(3, "FRA", 16, 40.0);
    assert!(!to_window(&mut e));
    assert_eq!(
        e.state
            .as_ref()
            .unwrap()
            .career
            .youth_international_totals
            .appearances,
        0
    );
}

#[test]
fn a_nationality_without_national_team_data_is_never_called() {
    let mut e = prepared(3, "ITA", 16, 80.0);
    assert!(e.view().unwrap().international.nation.is_none());
    assert!(!to_window(&mut e));
}

#[test]
fn the_youth_tournament_is_played_at_season_end() {
    let run = || {
        let mut e = prepared(5, "FRA", 16, 70.0);
        play_season(&mut e, 5, 5000);
        e
    };
    let e = run();
    let s = e.state.as_ref().unwrap();
    assert_eq!(s.phase, Phase::SeasonEnd);
    let t = s
        .career
        .tournaments
        .iter()
        .find(|t| t.tournament == "nations_cup_u17")
        .expect("played every season");
    assert!(t.nation_played && t.called_up);
    assert!((1..=3).contains(&t.appearances));
    assert!(t.stage.is_some());
    assert_eq!(t.stage == Some(TournamentStage::Winner), t.winner == "FRA");
    let caps = &s.career.youth_international_totals;
    assert!(caps.appearances >= t.appearances as u32);
    assert!(caps.goals >= t.goals as u32);
    // Determinism.
    assert_eq!(run().state, e.state);
}

#[test]
fn senior_call_ups_need_a_high_level_and_a_good_club() {
    let mut e = prepared(3, "CAN", 24, 68.0);
    let s = e.state.as_ref().unwrap();
    // Level of the weakest nation, but an amateur club and no minutes: not enough.
    assert!(international::call_up(s).is_none());
    let s = e.state.as_mut().unwrap();
    s.protagonist_mut().attributes = Attributes::uniform(85.0);
    let (n, cat) = international::call_up(s).expect("a star is called anyway");
    assert_eq!((n.code.as_str(), cat), ("CAN", NationalCategory::Senior));
    assert_eq!(
        international::category_for_age(24),
        Some(NationalCategory::Senior)
    );
}

#[test]
fn a_career_with_international_windows_replays_identically() {
    let mut e = prepared(7, "FRA", 16, 70.0);
    play_season(&mut e, 7, 5000);
    let s = e.state.clone().unwrap();
    assert!(s.career.youth_international_totals.appearances > 0);
    // Replaying the command log from the (edited) start is not possible, so
    // check a pure career instead.
    let mut f = engine(7, "FRA");
    play_season(&mut f, 7, 5000);
    let s = f.state.clone().unwrap();
    assert_eq!(replay(&s.origin, &s.command_log).unwrap(), s);
}

#[test]
fn youth_national_teams_leave_the_world_once_the_character_is_a_senior() {
    let mut e = prepared(5, "FRA", 17, 70.0);
    play_season(&mut e, 5, 5000);
    let s = e.state.as_ref().unwrap();
    let youth: Vec<_> = s
        .international
        .teams
        .iter()
        .filter(|t| t.category == NationalCategory::U17)
        .map(|t| t.club)
        .collect();
    assert_eq!(youth.len(), 8);
    e.state.as_mut().unwrap().offers.clear();
    e.apply(&Command::StartNextSeason).unwrap();
    let s = e.state.as_ref().unwrap();
    assert!(s
        .international
        .teams
        .iter()
        .all(|t| t.category == NationalCategory::Senior));
    assert!(youth.iter().all(|id| s.clubs.iter().all(|c| c.id != *id)));
    assert!(s
        .players
        .values()
        .all(|p| p.club.is_none_or(|c| s.clubs.iter().any(|x| x.id == c))));
}

#[test]
fn a_senior_called_up_plays_the_window_match_instead_of_a_club_match() {
    // Regression (FOO-10 review 2): the 18 senior clubs played in the window
    // week, so no senior was ever called up (senior caps 0.00).
    let mut e = engine(5, "CAN");
    play_season(&mut e, 5, 5000);
    let s = e.state.as_mut().unwrap();
    s.protagonist_mut().age = 17;
    s.offers.clear();
    e.apply(&Command::StartNextSeason).unwrap();
    let s = e.state.as_mut().unwrap();
    s.narrative.active = None;
    assert_eq!(s.protagonist().age, 18);
    assert_ne!(s.competition.id, "regional_u14");
    assert!(s
        .competition
        .fixtures
        .iter()
        .all(|f| f.week != international::window_week()));
    let p = s.protagonist_mut();
    p.attributes = Attributes::uniform(90.0);
    p.state.form = 60.0;
    assert!(to_window(&mut e), "called up at the window");
    let v = e.view().unwrap();
    assert_ne!(v.match_team, Some(v.club.id));
    e.apply(&Command::StartMatch).unwrap();
    if e.view().unwrap().phase == Phase::Match {
        e.apply(&Command::MatchSimulateRest).unwrap();
    }
    e.apply(&Command::FinishMatch).unwrap();
    let s = e.state.as_ref().unwrap();
    assert_eq!(s.career.international_totals.appearances, 1);
}

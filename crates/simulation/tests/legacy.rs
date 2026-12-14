//! Lot 14: ageing, position changes, retirement, biography, legacy.

use fl_domain::contracts::{Command, Phase};
use fl_domain::player::Position;
use fl_domain::{Attr, Attributes};
use fl_simulation::autoplay::{default_input, play_season};
use fl_simulation::{legacy, replay, Engine, GameState};

fn engine(seed: u32) -> Engine {
    let mut e = Engine::new();
    e.apply(&Command::NewCareer {
        input: default_input(seed, Position::St),
    })
    .unwrap();
    e
}

fn st(e: &mut Engine) -> &mut GameState {
    e.state.as_mut().unwrap()
}

/// Season review at a given age.
fn review_at(seed: u32, age: u8) -> Engine {
    let mut e = engine(seed);
    play_season(&mut e, seed as u64, 5000);
    st(&mut e).protagonist_mut().age = age;
    e
}

#[test]
fn veterans_lose_pace_and_professionals_lose_less() {
    let speed_after = |professionalism: f32| {
        let mut e = review_at(3, 33);
        let s = st(&mut e);
        s.protagonist_mut().attributes = Attributes::uniform(70.0);
        s.protagonist_mut()
            .attributes
            .set(Attr::Professionalism, professionalism);
        s.offers.clear();
        e.apply(&Command::StartNextSeason).unwrap();
        st(&mut e).protagonist().attributes.get(Attr::Speed)
    };
    let careless = speed_after(20.0);
    let pro = speed_after(95.0);
    assert!(careless < 70.0);
    assert!(pro > careless, "{pro} vs {careless}");
    // No decline before 31.
    let mut e = review_at(3, 25);
    st(&mut e).protagonist_mut().attributes = Attributes::uniform(70.0);
    st(&mut e).offers.clear();
    e.apply(&Command::StartNextSeason).unwrap();
    assert!(st(&mut e).protagonist().attributes.get(Attr::Speed) >= 70.0);
}

#[test]
fn a_position_change_must_suit_the_character() {
    let mut e = engine(3);
    st(&mut e).narrative.active = None;
    let v = e.view().unwrap();
    let gk = v
        .position_options
        .iter()
        .find(|o| o.position == Position::Gk)
        .unwrap();
    assert!(!gk.allowed);
    assert!(e
        .apply(&Command::ChangePosition {
            position: Position::Gk
        })
        .is_err());
    let secondary = st(&mut e).protagonist().secondary_position;
    let target = v
        .position_options
        .iter()
        .find(|o| o.allowed)
        .map(|o| o.position)
        .expect("a neighbour position");
    e.apply(&Command::ChangePosition { position: target })
        .unwrap();
    let s = st(&mut e);
    assert_eq!(s.protagonist().position, target);
    assert_eq!(s.protagonist().secondary_position, Some(Position::St));
    assert!(s
        .career
        .journal
        .iter()
        .any(|j| j.key == "journal.position_change"));
    let _ = secondary;
}

#[test]
fn retirement_is_decided_at_a_season_review_from_thirty() {
    let mut e = review_at(3, 29);
    assert!(e.apply(&Command::Retire).is_err());
    st(&mut e).protagonist_mut().age = 30;
    assert!(e.view().unwrap().retirement.can_retire);
    e.apply(&Command::Retire).unwrap();
    let v = e.view().unwrap();
    assert_eq!(v.phase, Phase::Retired);
    assert!(v.biography.retired_season.is_some());
    assert!(e.apply(&Command::StartNextSeason).is_err());
    assert!(e.apply(&Command::AdvanceWeek).is_err());
    let s = st(&mut e);
    assert!(s.protagonist().retired);
    assert!(s.career.journal.iter().any(|j| j.key == "journal.retired"));
    assert!(legacy::hall_of_fame_entry(s).is_some());
}

#[test]
fn at_forty_the_character_must_retire() {
    let mut e = review_at(3, 40);
    let v = e.view().unwrap();
    assert!(v.retirement.forced);
    assert!(e.apply(&Command::StartNextSeason).is_err());
    e.apply(&Command::Retire).unwrap();
}

#[test]
fn a_full_career_has_a_coherent_biography_and_replays() {
    let mut e = engine(17);
    for _ in 0..12 {
        play_season(&mut e, 17, 5000);
        let v = e.view().unwrap();
        if let Some(o) = v
            .contract
            .offers
            .iter()
            .find(|o| o.status == fl_domain::employment::OfferStatus::Open)
        {
            e.apply(&Command::AnswerOffer {
                offer: o.id,
                accept: true,
            })
            .unwrap();
        }
        e.apply(&Command::StartNextSeason).unwrap();
    }
    play_season(&mut e, 17, 5000);
    let v = e.view().unwrap();
    let b = &v.biography;
    // One chapter per club stint, in order; totals add up.
    let s = e.state.as_ref().unwrap();
    let mut stints = 0;
    let mut last = None;
    for r in &s.career.season_history {
        if last != Some(&r.club_name) {
            stints += 1;
            last = Some(&r.club_name);
        }
    }
    assert_eq!(b.chapters.len(), stints);
    assert_eq!(b.totals, s.career.career_totals);
    // Every league title in the journal is an honour.
    let titles = s
        .career
        .journal
        .iter()
        .filter(|j| j.key == "journal.champion")
        .count();
    let honours = b
        .honours
        .iter()
        .filter(|h| h.line.key == "honour.league_title")
        .count();
    assert_eq!(titles, honours);
    assert!(b.legacy > 0.0);
    assert_eq!(replay(&s.origin, &s.command_log).unwrap(), *s);
}

#[test]
fn the_biography_tells_each_moment_once() {
    // Regression: "scouts are interested" appeared after every season.
    let mut e = engine(13);
    for _ in 0..4 {
        play_season(&mut e, 13, 5000);
        e.apply(&Command::StartNextSeason).unwrap();
    }
    let s = st(&mut e);
    s.career.journal.push(fl_domain::career::JournalEntry {
        season: 1,
        week: 11,
        age: 13,
        key: "journal.scout_interest".into(),
        params: Default::default(),
        importance: 3,
    });
    s.career.journal.push(fl_domain::career::JournalEntry {
        season: 2,
        week: 11,
        age: 14,
        key: "journal.scout_interest".into(),
        params: Default::default(),
        importance: 3,
    });
    let b = legacy::biography(s);
    let count = b
        .chapters
        .iter()
        .flat_map(|c| c.lines.iter())
        .filter(|l| l.key == "journal.scout_interest")
        .count();
    assert_eq!(count, 1);
}

#[test]
fn a_long_season_never_discounts_an_earlier_one() {
    // Regression (FOO-10 review): the pace of past seasons came from the current
    // data and was averaged over the career, so adding a 34-match-day season
    // lowered what an earlier 10-match-day season had already brought.
    let mut e = review_at(17, 20);
    let s = st(&mut e);
    let before = legacy::legacy_score(s);
    assert!(before > 0.0);
    let mut long = s.career.season_history.last().unwrap().clone();
    long.stats = fl_domain::player::SeasonStats {
        appearances: 34,
        ..Default::default()
    };
    long.match_pace = 10.0 / 34.0;
    s.career.career_totals.appearances += 34;
    s.career.season_history.push(long);
    let after = legacy::legacy_score(s);
    assert!(after >= before, "{after} < {before}");
    // The added season weighs what it was played at.
    assert!((after - before - 34.0 * 0.15 * (10.0 / 34.0)).abs() < 0.2);
}

#[test]
fn a_season_record_saved_before_the_pace_existed_counts_in_full() {
    let mut e = review_at(17, 20);
    let rec = st(&mut e).career.season_history.last().unwrap().clone();
    let mut v = serde_json::to_value(&rec).unwrap();
    v.as_object_mut().unwrap().remove("match_pace");
    let old: fl_domain::career::SeasonRecord = serde_json::from_value(v).unwrap();
    assert_eq!(old.match_pace, 1.0);
}

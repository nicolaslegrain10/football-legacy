//! Lot 13: rival, press, sponsors and personal life.

use fl_domain::contracts::{Command, Phase};
use fl_domain::employment::*;
use fl_domain::player::Position;
use fl_simulation::autoplay::{default_input, play_season};
use fl_simulation::{life, Engine, GameState};

fn engine(seed: u32) -> Engine {
    let mut e = Engine::new();
    e.apply(&Command::NewCareer {
        input: default_input(seed, Position::St),
    })
    .unwrap();
    e
}

fn st(e: &Engine) -> &GameState {
    e.state.as_ref().unwrap()
}

#[test]
fn a_rival_of_the_same_generation_is_picked_in_another_club() {
    let e = engine(3);
    let s = st(&e);
    let r = s.career.rivalry.as_ref().expect("rival");
    let rival = &s.players[&r.rival];
    let me = s.protagonist();
    assert_ne!(rival.club, me.club);
    assert!(s.competition.clubs.contains(&rival.club.unwrap()));
    assert!(rival.age.abs_diff(me.age) <= 1);
    assert_eq!(rival.position.is_attacker(), me.position.is_attacker());
    assert!(s.career.has_flag("has_rival"));
    assert!(s.career.relationships[&r.rival].affinity < 0.0);
}

#[test]
fn head_to_head_counts_only_matches_both_played() {
    let mut e = engine(3);
    play_season(&mut e, 3, 5000);
    let s = st(&e);
    let r = s.career.rivalry.as_ref().unwrap();
    assert!(r.meetings <= 2);
    assert_eq!(r.wins + r.draws + r.losses, r.meetings);
    assert!(r.my_goals as u32 <= s.protagonist().season.goals);
    assert!(r.rival_goals as u32 <= s.players[&r.rival].season.goals);
    let v = e.view().unwrap().life.rival.unwrap();
    assert_eq!(v.rivalry, *r);
}

#[test]
fn the_rival_follows_the_character_to_his_new_league() {
    let mut e = engine(3);
    play_season(&mut e, 3, 5000);
    e.state.as_mut().unwrap().career.set_flag("academy_join");
    e.apply(&Command::StartNextSeason).unwrap();
    let s = st(&e);
    let r = s.career.rivalry.as_ref().unwrap();
    let club = s.players[&r.rival].club.unwrap();
    assert_eq!(s.competition.id, "academy_u16");
    assert!(s.competition.clubs.contains(&club));
    assert_ne!(club, s.club);
    assert_eq!(
        s.clubs
            .iter()
            .filter(|c| c.squad.contains(&r.rival))
            .count(),
        1
    );
    assert!(s
        .career
        .journal
        .iter()
        .any(|j| j.key == "journal.rival_moved"));
}

#[test]
fn every_headline_is_localised_and_the_feed_is_bounded() {
    let fr: serde_json::Value =
        serde_json::from_str(include_str!("../../../game-data/localization/fr.json")).unwrap();
    let mut e = engine(8);
    for _ in 0..3 {
        play_season(&mut e, 8, 5000);
        e.apply(&Command::StartNextSeason).unwrap();
    }
    let s = st(&e);
    assert!(s.career.headlines.len() <= life::HEADLINE_LIMIT);
    for h in &s.career.headlines {
        let text = fr[&h.key]
            .as_str()
            .unwrap_or_else(|| panic!("missing {}", h.key));
        for k in h.params.keys() {
            assert!(text.contains(&format!("{{{k}}}")), "{} lacks {k}", h.key);
        }
    }
}

fn famous_adult_at_review(seed: u32) -> Engine {
    let mut e = engine(seed);
    play_season(&mut e, seed as u64, 5000);
    let s = e.state.as_mut().unwrap();
    assert_eq!(s.phase, Phase::SeasonEnd);
    s.protagonist_mut().age = 18;
    s.protagonist_mut().state.reputation_local = 90.0;
    life::season_end(s);
    e
}

#[test]
fn media_attention_brings_sponsor_offers_that_pay_at_the_next_review() {
    let mut e = famous_adult_at_review(4);
    let offers = e.view().unwrap().life.sponsor_offers;
    assert!(!offers.is_empty() && offers.len() <= 2);
    // Best paying brands first, amounts scaled by attention.
    assert!(offers
        .windows(2)
        .all(|w| w[0].deal.yearly_amount >= w[1].deal.yearly_amount));
    let o = offers[0].clone();
    e.apply(&Command::AnswerSponsor {
        offer: o.id,
        accept: true,
    })
    .unwrap();
    assert!(e
        .apply(&Command::AnswerSponsor {
            offer: o.id,
            accept: true
        })
        .is_err());
    let s = e.state.as_mut().unwrap();
    assert_eq!(s.career.sponsors.len(), 1);
    // Next review: the deal pays (no contract, so the income is the sponsor's).
    s.date.season += 1;
    s.career.finances = Finances::default();
    life::season_end(s);
    assert_eq!(s.career.finances.last_income, o.deal.yearly_amount as i64);
    assert_eq!(
        s.career.finances.savings,
        o.deal.yearly_amount as i64 - life::LIFESTYLE_COSTS[0] as i64
    );
}

#[test]
fn an_image_clause_ends_the_deal_after_bad_press() {
    let mut e = famous_adult_at_review(4);
    let s = e.state.as_mut().unwrap();
    let season = s.date.season;
    s.career.sponsors.push(SponsorDeal {
        brand: "maree_haute".into(),
        brand_name: "Marée Haute".into(),
        yearly_amount: 9000,
        clause: SponsorClause::Image,
        start_season: season,
        end_season: season + 1,
    });
    for _ in 0..3 {
        life::headline(s, "media.benched", &[], Tone::Negative);
    }
    life::season_end(s);
    assert!(s.career.sponsors.iter().all(|d| d.brand != "maree_haute"));
    assert!(s
        .career
        .journal
        .iter()
        .any(|j| j.key == "journal.sponsor_lost"));
}

#[test]
fn lifestyle_depends_on_age_and_means() {
    let mut e = engine(4);
    let s = e.state.as_mut().unwrap();
    s.narrative.active = None;
    assert_eq!(life::allowed_lifestyles(s), vec![Lifestyle::Modest]);
    assert!(e
        .apply(&Command::SetLifestyle {
            lifestyle: Lifestyle::Flashy
        })
        .is_err());
    let s = e.state.as_mut().unwrap();
    s.protagonist_mut().age = 19;
    s.career.finances.savings = 50_000;
    e.apply(&Command::SetLifestyle {
        lifestyle: Lifestyle::Flashy,
    })
    .unwrap();
    let s = e.state.as_mut().unwrap();
    let fatigue = s.protagonist().state.fatigue;
    life::weekly(s);
    assert!(s.protagonist().state.fatigue > fatigue);
    // Spending more than earning brings the character back to a modest life.
    s.career.finances.savings = 10_000;
    s.phase = Phase::SeasonEnd;
    life::season_end(s);
    assert!(s.career.finances.savings < 0);
    assert_eq!(s.career.finances.lifestyle, Lifestyle::Modest);
}

#[test]
fn rival_events_bind_the_rival_wherever_he_plays() {
    let mut e = engine(3);
    let s = e.state.as_mut().unwrap();
    s.narrative.active = None;
    s.protagonist_mut().age = 15;
    assert!(fl_simulation::narrative::trigger(
        s,
        "rival_press_comparison"
    ));
    let v = e.view().unwrap();
    let rival = v.life.rival.unwrap();
    assert_eq!(v.pending_event.unwrap().params["rival"], rival.name);
    e.apply(&Command::ResolveEvent {
        choice: "provoke".into(),
    })
    .unwrap();
    let after = e.view().unwrap().life.rival.unwrap();
    assert!(after.affinity < rival.affinity);
}

#[test]
fn saves_from_before_lot_13_still_load() {
    let e = engine(3);
    let mut json = serde_json::to_value(st(&e)).unwrap();
    let career = json["career"].as_object_mut().unwrap();
    for k in [
        "rivalry",
        "headlines",
        "sponsors",
        "sponsor_offers",
        "finances",
    ] {
        career.remove(k);
    }
    let s: GameState = serde_json::from_value(json).unwrap();
    assert!(s.career.rivalry.is_none() && s.career.finances.savings == 0);
}

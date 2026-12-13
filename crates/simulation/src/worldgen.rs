//! World and career creation from game data + seed.

use crate::data::{GameData, NamesFile};
use crate::narrative::NarrativeState;
use crate::rng::Rng;
use crate::state::{GameState, ENGINE_VERSION, STATE_FORMAT};
use fl_domain::career::{Career, FamilyBackground, NewCareerInput, WeekPlan};
use fl_domain::contracts::Phase;
use fl_domain::player::*;
use fl_domain::world::{Club, Coach, GameDate};
use fl_domain::{Attr, Attributes, ClubId, PlayerId};
use std::collections::BTreeMap;

/// Squad template per club (position, count).
pub const SQUAD_TEMPLATE: &[(Position, u8)] = &[
    (Position::Gk, 2),
    (Position::Cb, 3),
    (Position::Fb, 3),
    (Position::Dm, 1),
    (Position::Cm, 3),
    (Position::Am, 1),
    (Position::W, 2),
    (Position::St, 2),
];

/// Positions offered at career creation, in display order (FOO-20).
pub const POSITIONS: [Position; 8] = [
    Position::St,
    Position::W,
    Position::Am,
    Position::Cm,
    Position::Dm,
    Position::Fb,
    Position::Cb,
    Position::Gk,
];

/// Archetypes offered for a position at career creation, the default first
/// (FOO-20: moved from the UI to the engine).
pub fn archetypes_for(p: Position) -> &'static [Archetype] {
    use Archetype::*;
    match p {
        Position::St => &[InstinctiveScorer, Poacher, TargetMan],
        Position::W => &[TechnicalWinger, PacyWinger],
        Position::Am => &[Playmaker],
        Position::Cm => &[BoxToBox, Playmaker],
        Position::Dm => &[BallWinner, BoxToBox],
        Position::Fb => &[AttackingFullback],
        Position::Cb => &[Stopper, BallPlayingDefender],
        Position::Gk => &[ShotStopper, SweeperKeeper],
    }
}

pub fn archetype_boosts(a: Archetype) -> &'static [(Attr, f32)] {
    use Attr::*;
    match a {
        Archetype::InstinctiveScorer => &[
            (Finishing, 9.0),
            (Composure, 6.0),
            (Anticipation, 6.0),
            (Acceleration, 4.0),
        ],
        Archetype::Poacher => &[
            (Finishing, 8.0),
            (Positioning, 8.0),
            (Anticipation, 6.0),
            (Reactions, 4.0),
        ],
        Archetype::TargetMan => &[
            (Heading, 9.0),
            (Strength, 8.0),
            (BallControl, 5.0),
            (Finishing, 4.0),
        ],
        Archetype::TechnicalWinger => &[
            (Dribbling, 9.0),
            (Technique, 7.0),
            (Crossing, 5.0),
            (Agility, 5.0),
        ],
        Archetype::PacyWinger => &[
            (Speed, 9.0),
            (Acceleration, 9.0),
            (Dribbling, 4.0),
            (Crossing, 4.0),
        ],
        Archetype::Playmaker => &[
            (Vision, 9.0),
            (ShortPassing, 7.0),
            (Creativity, 7.0),
            (Technique, 4.0),
        ],
        Archetype::BoxToBox => &[
            (Stamina, 9.0),
            (ShortPassing, 5.0),
            (Tackling, 5.0),
            (Determination, 5.0),
        ],
        Archetype::BallWinner => &[
            (Tackling, 9.0),
            (Interceptions, 8.0),
            (Strength, 5.0),
            (Positioning, 4.0),
        ],
        Archetype::BallPlayingDefender => &[
            (ShortPassing, 7.0),
            (LongPassing, 7.0),
            (Positioning, 6.0),
            (Composure, 5.0),
        ],
        Archetype::Stopper => &[
            (Tackling, 8.0),
            (Heading, 8.0),
            (Strength, 7.0),
            (Positioning, 4.0),
        ],
        Archetype::AttackingFullback => &[
            (Crossing, 8.0),
            (Stamina, 7.0),
            (Speed, 6.0),
            (Dribbling, 4.0),
        ],
        Archetype::ShotStopper => &[
            (GkReflexes, 10.0),
            (GkOneOnOne, 7.0),
            (GkHandling, 6.0),
            (Reactions, 4.0),
        ],
        Archetype::SweeperKeeper => &[
            (GkRushingOut, 9.0),
            (GkDistribution, 8.0),
            (GkReading, 6.0),
            (ShortPassing, 4.0),
        ],
    }
}

fn gen_attributes(rng: &mut Rng, pos: Position, level: f32) -> Attributes {
    let mut a = Attributes::default();
    let keys = pos.key_attributes();
    for attr in Attr::ALL {
        let is_gk_attr = attr.group() == fl_domain::AttrGroup::Goalkeeping;
        let base = match (pos == Position::Gk, is_gk_attr) {
            (true, true) => level + 2.0,
            (false, true) => 12.0,
            (true, false) => level - 10.0,
            (false, false) => level - 6.0,
        };
        let key_bonus = keys
            .iter()
            .find(|(k, _)| *k == attr)
            .map(|(_, w)| 3.0 + w * 2.0)
            .unwrap_or(0.0);
        let v = base + key_bonus + rng.normal() * 5.0;
        a.set(attr, v);
    }
    // Personality-like mental attributes are spread independently of position.
    for attr in [
        Attr::Determination,
        Attr::Professionalism,
        Attr::Leadership,
        Attr::Adaptability,
        Attr::Consistency,
    ] {
        a.set(attr, rng.range_f32(25.0, 70.0));
    }
    a
}

fn gen_personality(rng: &mut Rng) -> Personality {
    Personality {
        ambition: rng.range_f32(20.0, 90.0),
        loyalty: rng.range_f32(20.0, 90.0),
        temperament: rng.range_f32(20.0, 90.0),
        sociability: rng.range_f32(20.0, 90.0),
        resilience: rng.range_f32(20.0, 90.0),
    }
}

fn gen_name(
    rng: &mut Rng,
    pools: &[NamesFile],
    country: &str,
    id: PlayerId,
) -> (String, String, String) {
    // Mostly local players, some from abroad. The origin is drawn from a
    // stream of its own so that adding name pools leaves every other draw of
    // the world generation unchanged.
    let mut origin = Rng::stream(id as u64, "nationality", &[]);
    let local: Vec<&NamesFile> = pools.iter().filter(|p| p.nationality == country).collect();
    let pool = if !local.is_empty() && origin.chance(0.85) {
        local[0]
    } else {
        origin.pick(pools).expect("validated: at least one pool")
    };
    (
        rng.pick(&pool.first_names).cloned().unwrap_or_default(),
        rng.pick(&pool.last_names).cloned().unwrap_or_default(),
        pool.nationality.clone(),
    )
}

#[allow(clippy::too_many_arguments)]
pub fn gen_player(
    rng: &mut Rng,
    data: &GameData,
    id: PlayerId,
    pos: Position,
    level: f32,
    age: u8,
    club: Option<ClubId>,
    shirt: u8,
    country: &str,
) -> Player {
    let (first, last, nat) = gen_name(rng, &data.names, country, id);
    let secondary = match pos {
        Position::St => Some(Position::W),
        Position::W => Some(Position::Am),
        Position::Cm => Some(Position::Dm),
        Position::Cb => Some(Position::Fb),
        _ => None,
    };
    let state = DynamicState {
        form: rng.range_f32(40.0, 65.0),
        coach_confidence: rng.range_f32(40.0, 65.0),
        ..Default::default()
    };
    Player {
        id,
        first_name: first,
        last_name: last,
        age,
        nationality: nat,
        position: pos,
        secondary_position: secondary,
        foot: if rng.chance(0.75) {
            Foot::Right
        } else {
            Foot::Left
        },
        shirt_number: shirt,
        club,
        attributes: gen_attributes(rng, pos, level),
        potential: (level + 25.0 + rng.normal() * 10.0).clamp(35.0, 95.0),
        personality: gen_personality(rng),
        state,
        season: SeasonStats::default(),
        retired: false,
    }
}

pub fn validate_input(input: &NewCareerInput) -> Result<(), String> {
    let ok_name = |s: &str| {
        let t = s.trim();
        !t.is_empty() && t.chars().count() <= 30
    };
    if !ok_name(&input.first_name) || !ok_name(&input.last_name) {
        return Err("invalid_name".into());
    }
    if input.hometown.chars().count() > 40
        || input.favourite_club.chars().count() > 40
        || input.nationality.chars().count() > 8
    {
        return Err("invalid_text_length".into());
    }
    if !(1..=99).contains(&input.shirt_number) {
        return Err("invalid_shirt_number".into());
    }
    if input.secondary_position == Some(input.position) {
        return Err("secondary_equals_primary".into());
    }
    Ok(())
}

/// Create a career on the given data set (FOO-20: injected, not global).
pub fn new_career(input: &NewCareerInput, data: &GameData) -> Result<GameState, String> {
    validate_input(input)?;
    let seed = input.seed as u64;
    let mut rng = Rng::stream(seed, "worldgen", &[]);

    let mut players = BTreeMap::new();
    let mut clubs = Vec::new();
    let mut next_id: PlayerId = 1;
    for (ci, key) in data.competition.clubs.iter().enumerate() {
        let def = data
            .clubs
            .iter()
            .find(|c| &c.key == key)
            .expect("validated");
        let club_id = (ci + 1) as ClubId;
        let mut squad = Vec::new();
        let mut shirt = 1u8;
        for (pos, n) in SQUAD_TEMPLATE {
            for _ in 0..*n {
                let p = gen_player(
                    &mut rng,
                    data,
                    next_id,
                    *pos,
                    def.squad_level,
                    13,
                    Some(club_id),
                    shirt,
                    &def.country,
                );
                squad.push(p.id);
                players.insert(p.id, p);
                next_id += 1;
                shirt += 1;
            }
        }
        clubs.push(Club {
            id: club_id,
            name: def.name.clone(),
            short_name: def.short_name.clone(),
            city: def.city.clone(),
            primary_color: def.primary_color.clone(),
            secondary_color: def.secondary_color.clone(),
            reputation: def.reputation,
            facilities: def.facilities,
            coach: Coach {
                name: def.coach.name.clone(),
                philosophy: def.coach.philosophy,
                formation: def.coach.formation,
                quality: def.coach.quality,
                youth_trust: def.coach.youth_trust,
            },
            squad,
        });
    }

    // The character joins the most modest local club (first in the list):
    // the climb starts from the bottom.
    let my_club: ClubId = 1;
    let my_id = next_id;
    next_id += 1;
    let level = data
        .clubs
        .iter()
        .find(|c| c.key == data.competition.clubs[0])
        .expect("validated")
        .squad_level;
    let mut me = gen_player(
        &mut rng,
        data,
        my_id,
        input.position,
        level,
        13,
        Some(my_club),
        input.shirt_number,
        crate::data::HOME_COUNTRY,
    );
    me.first_name = input.first_name.trim().to_string();
    me.last_name = input.last_name.trim().to_string();
    me.nationality = input.nationality.clone();
    me.secondary_position = input.secondary_position;
    me.foot = input.foot;
    for (attr, boost) in archetype_boosts(input.archetype) {
        me.attributes.add(*attr, *boost);
    }
    // Hidden potential: wide spread, NOT a destiny — it drifts with behaviour.
    me.potential = (68.0 + rng.normal() * 8.0).clamp(50.0, 88.0);
    me.state.coach_confidence = 45.0;
    me.state.form = 50.0;
    match input.family_background {
        FamilyBackground::FootballFamily => me.attributes.add(Attr::Anticipation, 3.0),
        FamilyBackground::Independent => {
            me.personality.resilience = (me.personality.resilience + 15.0).min(95.0)
        }
        _ => {}
    }
    // Shirt number clash: the character keeps the wanted number.
    for id in &clubs[0].squad {
        let p = players.get_mut(id).expect("squad player");
        if p.shirt_number == input.shirt_number {
            p.shirt_number = 99 - (p.id % 50) as u8;
        }
    }
    // An established competitor at the same position: the place has to be earned.
    let rival = clubs[0]
        .squad
        .iter()
        .copied()
        .filter(|id| players[id].position == input.position)
        .max_by(|a, b| {
            players[a]
                .overall()
                .total_cmp(&players[b].overall())
                .then(b.cmp(a))
        });
    if let Some(rid) = rival {
        let r = players.get_mut(&rid).expect("rival exists");
        for (attr, _) in input.position.key_attributes() {
            r.attributes.add(*attr, 1.5);
        }
        r.state.coach_confidence = 62.0;
        r.state.form = 58.0;
    }
    clubs[0].squad.push(my_id);
    players.insert(my_id, me);

    let mut relationships = BTreeMap::new();
    for id in &clubs[0].squad {
        if *id != my_id {
            relationships.insert(
                *id,
                fl_domain::career::Relationship {
                    affinity: rng.range_f32(-5.0, 15.0),
                    trust: 20.0,
                    memories: vec![],
                },
            );
        }
    }

    let club_ids: Vec<ClubId> = clubs.iter().map(|c| c.id).collect();
    let competition = crate::calendar::generate(&data.competition, &club_ids, 1);
    let (school, family) = match input.family_background {
        FamilyBackground::Academic => (70.0, 60.0),
        FamilyBackground::Supportive => (60.0, 75.0),
        FamilyBackground::FootballFamily => (55.0, 65.0),
        FamilyBackground::Independent => (55.0, 55.0),
    };

    let mut state = GameState {
        state_format: STATE_FORMAT,
        engine_version: ENGINE_VERSION.into(),
        data_version: data.version.clone(),
        seed,
        origin: input.clone(),
        date: GameDate { season: 1, week: 1 },
        phase: Phase::Week,
        players,
        clubs,
        competition,
        club: my_club,
        career: Career {
            player: my_id,
            archetype: input.archetype,
            hometown: input.hometown.trim().to_string(),
            family_background: input.family_background,
            favourite_club: input.favourite_club.trim().to_string(),
            ambition: input.ambition,
            school,
            family,
            relationships,
            flags: vec![],
            journal: vec![],
            plan: WeekPlan::default(),
            settings: input.settings.clone(),
            momentum: 1.0,
            momentum_weeks_left: 4,
            training_bonus: 1.0,
            benched_streak: 0,
            career_totals: SeasonStats::default(),
            season_history: vec![],
            match_records: Default::default(),
            scout_interest: 0.0,
            progress: vec![],
            contract: None,
            agent: None,
            contract_history: vec![],
            loan: None,
            international_totals: SeasonStats::default(),
            youth_international_totals: SeasonStats::default(),
            tournaments: vec![],
            rivalry: None,
            headlines: vec![],
            sponsors: vec![],
            sponsor_offers: vec![],
            finances: Default::default(),
            honours: vec![],
            retired_season: None,
        },
        narrative: NarrativeState::default(),
        lineup: None,
        session: None,
        last_report: None,
        last_training: None,
        season_summary: None,
        next_player_id: next_id,
        offers: vec![],
        leagues: vec![],
        international: Default::default(),
        command_log: vec![],
    };
    let club_name = state.club_ref().name.clone();
    crate::career::journal(
        &mut state,
        "journal.career_start",
        &[("club", club_name)],
        3,
    );
    crate::life::choose_rival(&mut state);
    crate::narrative::trigger(&mut state, "first_day");
    Ok(state)
}

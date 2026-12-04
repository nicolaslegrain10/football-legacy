//! Lot 11: the senior world renews itself every season. Veterans lose some
//! physical qualities and retire, and clubs fill the gaps with young players
//! from their academy. Deterministic (`Rng::stream`), applied at the start of a
//! season after everyone's age has increased.

use crate::career::journal;
use crate::data::GameData;
use crate::rng::Rng;
use crate::state::GameState;
use crate::worldgen::{gen_player, SQUAD_TEMPLATE};
use fl_domain::{Attr, ClubId, PlayerId};

/// Probability that a senior player retires at the start of a season.
pub fn retirement_chance(age: u8) -> f32 {
    match age {
        0..=32 => 0.0,
        33 => 0.15,
        34 => 0.3,
        35 => 0.5,
        36 => 0.7,
        _ => 1.0,
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Renewal {
    pub retired: u32,
    pub youth_intake: u32,
}

pub fn new_season(s: &mut GameState) -> Renewal {
    let mut rng = Rng::stream(s.seed, "lifecycle", &[s.date.season as u64]);
    let me = s.career.player;
    let mut out = Renewal::default();
    let mut clubs: Vec<ClubId> = s
        .clubs
        .iter()
        .map(|c| c.id)
        .filter(|id| crate::pyramid::division_of(s, *id).is_some())
        .collect();
    clubs.sort();
    for club in clubs {
        let squad = s.club_by_id(club).squad.clone();
        for pid in squad {
            if pid == me {
                continue;
            }
            let Some(p) = s.players.get_mut(&pid) else {
                continue;
            };
            if p.age >= 31 {
                let years = (p.age - 30) as f32;
                for a in [
                    Attr::Speed,
                    Attr::Acceleration,
                    Attr::Stamina,
                    Attr::Agility,
                ] {
                    p.attributes.add(a, -rng.range_f32(0.5, 1.5) * years / 2.0);
                }
            }
            if rng.chance(retirement_chance(p.age)) {
                retire(s, club, pid);
                out.retired += 1;
            }
        }
        out.youth_intake += refill(s, club, &mut rng);
    }
    out
}

fn retire(s: &mut GameState, club: ClubId, pid: PlayerId) {
    s.club_by_id_mut(club).squad.retain(|x| *x != pid);
    let close = s.career.relationships.get(&pid).map(|r| r.affinity >= 25.0);
    match close {
        // People the character knows stay in the world (relationships, memories).
        Some(close) => {
            let p = s.players.get_mut(&pid).expect("exists");
            p.retired = true;
            p.club = None;
            if close {
                let name = p.full_name();
                journal(s, "journal.teammate_retired", &[("name", name)], 1);
            }
        }
        // Strangers leave the save, which keeps it small over a long career.
        None => {
            s.players.remove(&pid);
        }
    }
}

/// Completes the squad template with 17-18 year-olds from the club's academy.
fn refill(s: &mut GameState, club: ClubId, rng: &mut Rng) -> u32 {
    let data = GameData::embedded();
    let c = s.club_by_id(club);
    let Some(def) = data.clubs.iter().find(|d| d.name == c.name) else {
        return 0;
    };
    let mut added = 0;
    for (pos, n) in SQUAD_TEMPLATE {
        let have = c_count(s, club, *pos);
        for _ in have..*n as usize {
            let used: Vec<u8> = s
                .club_by_id(club)
                .squad
                .iter()
                .filter_map(|id| s.players.get(id).map(|p| p.shirt_number))
                .collect();
            let shirt = (1..=99u8).find(|n| !used.contains(n)).unwrap_or(99);
            let pid = s.next_player_id;
            s.next_player_id += 1;
            let age = rng.range_u32(17, 18) as u8;
            let mut p = gen_player(
                rng,
                data,
                pid,
                *pos,
                def.squad_level - 6.0,
                age,
                Some(club),
                shirt,
                &def.country,
            );
            // Academy graduates have room to grow.
            p.potential = (p.potential + 5.0).min(95.0);
            s.players.insert(pid, p);
            s.club_by_id_mut(club).squad.push(pid);
            added += 1;
        }
    }
    added
}

fn c_count(s: &GameState, club: ClubId, pos: fl_domain::player::Position) -> usize {
    s.club_by_id(club)
        .squad
        .iter()
        .filter(|id| s.players.get(id).map(|p| p.position == pos) == Some(true))
        .count()
}

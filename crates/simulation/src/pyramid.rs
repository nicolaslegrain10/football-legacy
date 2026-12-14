//! Senior pyramid (lot 10): professional and amateur divisions simulated in
//! the background, promotion and relegation, and the rebuild of every
//! competition at the start of a season.

use crate::calendar;
use crate::career::{ensure_competition_clubs, journal};
use crate::data::{CompetitionDef, GameData};
use crate::rng::Rng;
use crate::state::GameState;
use fl_domain::world::Competition;
use fl_domain::{ClubId, FixtureId};
use std::collections::BTreeMap;

/// Age from which the senior divisions exist in the character's world.
pub const PYRAMID_AGE: u8 = 17;

/// Senior divisions, top first.
pub fn tier_defs() -> Vec<&'static CompetitionDef> {
    let mut v: Vec<_> = GameData::embedded()
        .competitions
        .iter()
        .filter(|c| c.tier > 0)
        .collect();
    v.sort_by(|a, b| a.country.cmp(&b.country).then(a.tier.cmp(&b.tier)));
    v
}

/// Country the character plays in (his club's competition), which decides
/// how much detail the other matches get.
pub fn home_country(s: &GameState) -> String {
    if let Some(d) = division_of(s, s.club) {
        return d.country.clone();
    }
    let name = &s.club_ref().name;
    GameData::embedded()
        .clubs
        .iter()
        .find(|c| &c.name == name)
        .map(|c| c.country.clone())
        .unwrap_or_else(|| crate::data::HOME_COUNTRY.to_string())
}

pub fn def(id: &str) -> Option<&'static CompetitionDef> {
    GameData::embedded()
        .competitions
        .iter()
        .find(|c| c.id == id)
}

pub fn next_fixture_id(s: &GameState) -> FixtureId {
    std::iter::once(&s.competition)
        .chain(s.leagues.iter())
        .flat_map(|c| c.fixtures.iter().map(|f| f.id))
        .max()
        .unwrap_or(0)
        + 1
}

/// Every existing competition of the senior pyramid (current one included).
fn senior_competitions(s: &GameState) -> impl Iterator<Item = &Competition> {
    std::iter::once(&s.competition)
        .chain(s.leagues.iter())
        .filter(|c| def(&c.id).map(|d| d.tier > 0).unwrap_or(false))
}

/// The senior division a club plays in this season, if any.
pub fn division_of(s: &GameState, club: ClubId) -> Option<&'static CompetitionDef> {
    if let Some(c) = senior_competitions(s).find(|c| c.clubs.contains(&club)) {
        return def(&c.id);
    }
    // Not built yet: the data set's initial composition.
    let name = &s.clubs.iter().find(|c| c.id == club)?.name;
    let key = &GameData::embedded()
        .clubs
        .iter()
        .find(|c| &c.name == name)?
        .key;
    tier_defs()
        .into_iter()
        .find(|d| d.clubs.iter().any(|k| k == key))
}

/// Creates every senior club (once).
pub fn ensure_clubs(s: &mut GameState) {
    let mut rng = Rng::stream(s.seed, "pyramid-clubs", &[s.date.season as u64]);
    for d in tier_defs() {
        ensure_competition_clubs(s, d, &mut rng);
    }
}

/// Club ids of a data competition, in the data order (clubs are created if needed).
fn data_members(s: &mut GameState, d: &CompetitionDef) -> Vec<ClubId> {
    let mut rng = Rng::stream(s.seed, "pyramid-clubs", &[s.date.season as u64]);
    ensure_competition_clubs(s, d, &mut rng)
}

/// End of season: who goes up and down. Returns the composition of each
/// senior division for the next season (empty if the pyramid has not been
/// played yet). Journals the character's club's fate.
pub fn promotions(s: &mut GameState) -> BTreeMap<String, Vec<ClubId>> {
    let mut tables: BTreeMap<(String, u8), (String, Vec<ClubId>)> = BTreeMap::new();
    for c in senior_competitions(s) {
        let d = def(&c.id).expect("senior");
        let finished = !c.fixtures.is_empty() && c.fixtures.iter().all(|f| f.result.is_some());
        let order: Vec<ClubId> = if finished {
            calendar::table(c, d.points_win, d.points_draw)
                .iter()
                .map(|r| r.club)
                .collect()
        } else {
            c.clubs.clone()
        };
        tables.insert((d.country.clone(), d.tier), (c.id.clone(), order));
    }
    let mut next: BTreeMap<String, Vec<ClubId>> = tables
        .values()
        .map(|(id, order)| (id.clone(), order.clone()))
        .collect();
    let my_club = s.club;
    let mut moved: Option<&'static str> = None;
    for d in tier_defs() {
        let Some(below) = tier_defs()
            .into_iter()
            .find(|x| x.country == d.country && x.tier == d.tier + 1)
        else {
            continue;
        };
        let (Some((_, upper)), Some((_, lower))) = (
            tables.get(&(d.country.clone(), d.tier)),
            tables.get(&(below.country.clone(), below.tier)),
        ) else {
            continue;
        };
        let finished = |id: &str| {
            senior_competitions(s)
                .find(|c| c.id == id)
                .map(|c| !c.fixtures.is_empty() && c.fixtures.iter().all(|f| f.result.is_some()))
                .unwrap_or(false)
        };
        if !finished(&d.id) || !finished(&below.id) {
            continue;
        }
        let n = d.relegated as usize;
        let down: Vec<ClubId> = upper[upper.len() - n..].to_vec();
        let up: Vec<ClubId> = lower[..n].to_vec();
        let u = next.get_mut(&d.id).expect("upper");
        u.retain(|c| !down.contains(c));
        u.extend(up.iter().copied());
        let l = next.get_mut(&below.id).expect("lower");
        l.retain(|c| !up.contains(c));
        l.extend(down.iter().copied());
        if up.contains(&my_club) {
            moved = Some("journal.club_promoted");
        }
        if down.contains(&my_club) {
            moved = Some("journal.club_relegated");
        }
    }
    if let Some(key) = moved {
        let name = s.club_ref().name.clone();
        journal(s, key, &[("club", name.clone())], 3);
        if key == "journal.club_promoted" {
            let season = s.date.season;
            crate::legacy::honour(s, season, "honour.promotion", &[("club", name.clone())]);
        }
        let (media, tone) = if key == "journal.club_promoted" {
            ("media.promoted", fl_domain::employment::Tone::Positive)
        } else {
            ("media.relegated", fl_domain::employment::Tone::Negative)
        };
        crate::life::headline(s, media, &[("club", name)], tone);
    }
    next
}

/// Save migration (FOO-10): a world built when divisions had 6 clubs keeps its
/// clubs, and every senior division is completed up to the size of the data
/// set with the data clubs that are not in any division yet (data order). A
/// division already at its size, or above, is left alone.
pub fn top_up_divisions(s: &mut GameState, members: &mut BTreeMap<String, Vec<ClubId>>) {
    for d in tier_defs() {
        if !members.contains_key(&d.id) {
            continue;
        }
        let missing = d.clubs.len().saturating_sub(members[&d.id].len());
        if missing == 0 {
            continue;
        }
        let candidates = data_members(s, d);
        let placed: std::collections::BTreeSet<ClubId> =
            members.values().flatten().copied().collect();
        let add: Vec<ClubId> = candidates
            .into_iter()
            .filter(|c| !placed.contains(c))
            .take(missing)
            .collect();
        members.get_mut(&d.id).expect("division").extend(add);
    }
}

/// Rebuilds the character's competition and the background divisions for the
/// new season. Youth leagues keep their composition; senior divisions use
/// `memberships` (from `promotions`) or the data set's initial composition.
pub fn rebuild(s: &mut GameState, memberships: BTreeMap<String, Vec<ClubId>>, first_id: FixtureId) {
    let data = GameData::embedded();
    let next_age = s.protagonist().age;
    let built = !memberships.is_empty();
    let mut members = memberships;
    if built || next_age >= PYRAMID_AGE {
        for d in tier_defs() {
            if !members.contains_key(&d.id) {
                let ids = data_members(s, d);
                members.insert(d.id.clone(), ids);
            }
        }
    }
    if built {
        top_up_divisions(s, &mut members);
    }
    let mut next_id = first_id;
    let mut gen = |d: &CompetitionDef, clubs: &[ClubId]| {
        let c = calendar::generate(d, clubs, next_id);
        next_id = c.fixtures.iter().map(|f| f.id).max().unwrap_or(next_id) + 1;
        c
    };
    let my_club = s.club;
    let mine = members
        .iter()
        .find(|(_, clubs)| clubs.contains(&my_club))
        .map(|(id, _)| id.clone());
    let mut leagues = Vec::new();
    let current = match &mine {
        Some(id) => {
            let d = def(id).expect("senior");
            gen(d, &members[id])
        }
        None => {
            // Youth league of the character's club.
            let name = s.club_ref().name.clone();
            let key = data
                .clubs
                .iter()
                .find(|c| c.name == name)
                .map(|c| c.key.clone())
                .unwrap_or_default();
            let d = data
                .competitions
                .iter()
                .find(|c| c.tier == 0 && c.clubs.contains(&key))
                .unwrap_or(&data.competition);
            let clubs = if d.id == s.competition.id {
                s.competition.clubs.clone()
            } else {
                let mut rng = Rng::stream(s.seed, "pyramid-clubs", &[s.date.season as u64]);
                ensure_competition_clubs(s, d, &mut rng)
            };
            gen(d, &clubs)
        }
    };
    for d in tier_defs() {
        if Some(&d.id) == mine.as_ref() {
            continue;
        }
        if let Some(clubs) = members.get(&d.id) {
            leagues.push(gen(d, clubs));
        }
    }
    s.competition = current;
    s.leagues = leagues;
}

/// Once the character plays senior football (19 and over), the youth clubs he
/// left are no longer simulated: they leave the world, with their players
/// unless the character knows them (relationships, rival). Keeps saves small.
/// Returns the number of clubs removed.
pub fn prune_youth(s: &mut GameState) -> usize {
    let data = GameData::embedded();
    if s.protagonist().age < 19 || def(&s.competition.id).map(|d| d.tier) == Some(0) {
        return 0;
    }
    let youth_names: Vec<&str> = data
        .competitions
        .iter()
        .filter(|c| c.tier == 0)
        .flat_map(|c| c.clubs.iter())
        .filter_map(|k| data.clubs.iter().find(|c| &c.key == k))
        .map(|c| c.name.as_str())
        .collect();
    let me = s.career.player;
    let (gone, kept): (Vec<_>, Vec<_>) = std::mem::take(&mut s.clubs)
        .into_iter()
        .partition(|c| youth_names.contains(&c.name.as_str()) && !c.squad.contains(&me));
    s.clubs = kept;
    for club in &gone {
        for pid in &club.squad {
            if s.career.relationships.contains_key(pid) {
                if let Some(p) = s.players.get_mut(pid) {
                    p.club = None;
                }
            } else {
                s.players.remove(pid);
            }
        }
    }
    gone.len()
}

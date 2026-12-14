//! Game data loading. The default data set (`game-data/`) is embedded at
//! compile time so the game runs fully offline; `GameData::from_json_files`
//! is the entry point for community data packs.

use crate::narrative::EventDef;
use crate::rng::fnv1a;
use fl_domain::world::{Formation, Philosophy};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct CoachDef {
    pub name: String,
    pub philosophy: Philosophy,
    pub formation: Formation,
    pub quality: f32,
    pub youth_trust: f32,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ClubDef {
    pub key: String,
    pub name: String,
    pub short_name: String,
    pub city: String,
    pub primary_color: String,
    pub secondary_color: String,
    pub reputation: f32,
    pub facilities: f32,
    pub squad_level: f32,
    pub coach: CoachDef,
    /// Senior club this youth team belongs to (lot 10).
    #[serde(default)]
    pub parent: Option<String>,
    /// Country code (lot 11).
    #[serde(default = "home_country")]
    pub country: String,
    /// Id of the entry of `sources` that backs this senior club's real city
    /// (FOO-10). Required for every club of a senior division.
    #[serde(default)]
    pub source: Option<String>,
}

/// Official source of a competition's size or a club's real city (FOO-10).
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct SourceDef {
    pub id: String,
    pub title: String,
    pub url: String,
    /// Date the source was read (`YYYY-MM-DD`).
    pub consulted: String,
}

/// Country of the data set's starting league.
pub const HOME_COUNTRY: &str = "FRA";

fn home_country() -> String {
    HOME_COUNTRY.to_string()
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ClubsFile {
    pub version: u32,
    pub clubs: Vec<ClubDef>,
    /// Sources cited by `ClubDef::source` and `CompetitionDef::source`.
    #[serde(default)]
    pub sources: Vec<SourceDef>,
    /// Official club names (normalised on comparison) no fictional club may
    /// reuse: the data set must not copy real identities (FOO-10).
    #[serde(default)]
    pub excluded_names: Vec<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct CompetitionDef {
    pub version: u32,
    pub id: String,
    pub name_key: String,
    pub age_category: String,
    pub rounds: u8,
    pub first_match_week: u8,
    pub rest_weeks_after_round: u8,
    pub half_length_minutes: u8,
    pub points_win: u16,
    pub points_draw: u16,
    pub clubs: Vec<String>,
    /// Clubs of this competition can offer professional contracts (lot 9).
    #[serde(default)]
    pub pro_contracts: bool,
    /// Level in the senior pyramid (1 = top); 0 for youth competitions (lot 10).
    #[serde(default)]
    pub tier: u8,
    /// Clubs going up to the tier above at the end of the season.
    #[serde(default)]
    pub promoted: u8,
    /// Clubs going down to the tier below at the end of the season.
    #[serde(default)]
    pub relegated: u8,
    /// Country code; tiers are counted within a country (lot 11).
    #[serde(default = "home_country")]
    pub country: String,
    /// Number of clubs of the real division in the reference season; a senior
    /// division must list exactly that many clubs (FOO-10). 0 = not checked.
    #[serde(default)]
    pub official_size: u8,
    /// Reference season of `official_size`, e.g. `2026/27`.
    #[serde(default)]
    pub reference_season: String,
    /// Id of the source of `official_size`.
    #[serde(default)]
    pub source: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct NamesFile {
    pub version: u32,
    pub nationality: String,
    pub first_names: Vec<String>,
    pub last_names: Vec<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct MatchBalance {
    pub possessions_per_minute: f32,
    pub home_advantage: f32,
    pub build_up_base: f32,
    pub final_third_base: f32,
    pub shot_given_final_third: f32,
    pub corner_given_final_third: f32,
    pub offside_given_final_third: f32,
    pub foul_given_final_third: f32,
    pub penalty_given_final_third: f32,
    pub foul_per_possession: f32,
    pub yellow_per_foul: f32,
    pub red_per_foul: f32,
    pub corner_to_shot: f32,
    pub assist_share: f32,
    pub big_chance_share: f32,
    pub good_chance_share: f32,
    pub block_share: f32,
    pub save_share_of_on_target: f32,
    pub goal_finishing_weight: f32,
    pub goal_keeper_weight: f32,
    pub strength_exponent: f32,
    pub substitution_minute_ratio: f32,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct InterventionBalance {
    pub rate_low: f32,
    pub rate_normal: f32,
    pub rate_high: f32,
    pub attack_share_striker: f32,
    /// Safety cap on QTEs in one match; declined choices use a separate guard.
    pub max_per_match: u8,
    pub defensive_trigger_rate: f32,
    /// QTEs planned for 90 minutes on the pitch (see `crate::cadence`).
    pub qte_per_90: f32,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct TrainingBalance {
    pub base_gain: f32,
    pub focus_multiplier: f32,
    pub unfocused_multiplier: f32,
    pub intensity_light: f32,
    pub intensity_normal: f32,
    pub intensity_intense: f32,
    pub fatigue_light: f32,
    pub fatigue_normal: f32,
    pub fatigue_intense: f32,
    pub weekly_recovery: f32,
    pub injury_fatigue_threshold: f32,
    pub injury_chance_per_point: f32,
    pub headroom_exponent: f32,
    pub match_experience_gain: f32,
    pub npc_weekly_gain: f32,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct NarrativeBalance {
    pub weekly_event_chance: f32,
    pub category_cooldown_weeks: u8,
}

/// Career milestone thresholds (FOO-56): a journal entry is written once when
/// the career total first reaches each value.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct MilestoneBalance {
    pub goals: Vec<u32>,
    pub apps: Vec<u32>,
    pub caps: Vec<u32>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Balancing {
    pub version: u32,
    #[serde(rename = "match")]
    pub match_: MatchBalance,
    pub intervention: InterventionBalance,
    pub training: TrainingBalance,
    pub narrative: NarrativeBalance,
    pub milestones: MilestoneBalance,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct AgentDef {
    pub id: String,
    pub name: String,
    pub strategy: fl_domain::employment::AgentStrategy,
    pub network: u8,
    pub negotiation: u8,
    pub reputation: u8,
    pub fee_percent: u8,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct AgentsFile {
    pub version: u32,
    pub agents: Vec<AgentDef>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct NationDef {
    pub code: String,
    pub name: String,
    pub short_name: String,
    pub primary_color: String,
    pub secondary_color: String,
    /// Level of the senior squad.
    pub strength: f32,
    /// Level of the U17 squad.
    pub youth_strength: f32,
    pub coach: CoachDef,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct TournamentDef {
    pub id: String,
    pub name_key: String,
    pub category: fl_domain::employment::NationalCategory,
    /// Played every `every` seasons, when `season % every == offset % every`.
    pub every: u16,
    pub offset: u16,
    /// Knockout bracket in seeding order (8 nations).
    pub nations: Vec<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct InternationalFile {
    pub version: u32,
    /// Week of the yearly international window (no league match that week).
    pub window_week: u8,
    pub nations: Vec<NationDef>,
    pub tournaments: Vec<TournamentDef>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct BrandDef {
    pub id: String,
    pub name: String,
    pub sector: String,
    /// Media attention (0..100) needed before the brand calls.
    pub min_attention: f32,
    /// Yearly amount at average attention, in euros.
    pub base_yearly: u32,
    pub clause: fl_domain::employment::SponsorClause,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct SponsorsFile {
    pub version: u32,
    pub max_active: u8,
    pub brands: Vec<BrandDef>,
}

/// A country of the data set (`countries/countries.json`): nationality offered
/// at career creation and code used by clubs, competitions and name pools.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct CountryDef {
    pub code: String,
    pub name_key: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct CountriesFile {
    pub version: u32,
    pub countries: Vec<CountryDef>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct EventsFile {
    pub version: u32,
    pub events: Vec<EventDef>,
}

#[derive(Debug, Clone)]
pub struct GameData {
    pub clubs: Vec<ClubDef>,
    /// Sources of the clubs' real cities and of the divisions' sizes (FOO-10).
    pub sources: Vec<SourceDef>,
    /// Official names the fictional clubs must not reuse (FOO-10).
    pub excluded_names: Vec<String>,
    /// Starting competition (amateur youth league).
    pub competition: CompetitionDef,
    /// Every competition of the data set, the starting one first.
    pub competitions: Vec<CompetitionDef>,
    pub names: Vec<NamesFile>,
    pub balancing: Balancing,
    pub events: Vec<EventDef>,
    pub agents: Vec<AgentDef>,
    pub international: InternationalFile,
    pub sponsors: SponsorsFile,
    /// Countries of the data set, in display order (FOO-20).
    pub countries: Vec<CountryDef>,
    /// Stable fingerprint of the data set; stored in saves.
    pub version: String,
}

pub struct RawFiles<'a> {
    pub clubs: &'a [&'a str],
    /// First entry = starting competition.
    pub competitions: &'a [&'a str],
    pub names: &'a [&'a str],
    pub balancing: &'a str,
    pub events: &'a [&'a str],
    /// File name of each entry of `events` (same order), quoted by validation.
    pub event_files: &'a [&'a str],
    pub agents: &'a [&'a str],
    pub international: &'a str,
    pub sponsors: &'a str,
    pub countries: &'a str,
}

/// `manifest.json` of a data folder (FOO-20): the files to load, by kind and
/// in order. The first competition is the starting one. Paths are relative
/// to the folder. The embedded data set lists the same files as
/// `game-data/manifest.json` (checked by a test).
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Manifest {
    pub version: u32,
    pub clubs: Vec<String>,
    pub competitions: Vec<String>,
    pub names: Vec<String>,
    pub balancing: String,
    pub events: Vec<String>,
    pub agents: Vec<String>,
    pub international: String,
    pub sponsors: String,
    pub countries: String,
}

impl Manifest {
    pub const FILE: &'static str = "manifest.json";

    /// Every file of the manifest, in loading order.
    pub fn files(&self) -> Vec<&str> {
        let mut v: Vec<&str> = Vec::new();
        v.extend(self.clubs.iter().map(String::as_str));
        v.extend(self.competitions.iter().map(String::as_str));
        v.extend(self.names.iter().map(String::as_str));
        v.push(&self.balancing);
        v.extend(self.events.iter().map(String::as_str));
        v.extend(self.agents.iter().map(String::as_str));
        v.push(&self.international);
        v.push(&self.sponsors);
        v.push(&self.countries);
        v
    }
}

const EMBEDDED_EVENTS: &[&str] = &[
    include_str!("../../../game-data/events/youth_core.json"),
    include_str!("../../../game-data/events/youth_chains.json"),
    include_str!("../../../game-data/events/youth_life.json"),
    include_str!("../../../game-data/events/youth_contracts.json"),
    include_str!("../../../game-data/events/youth_personal.json"),
    include_str!("../../../game-data/events/senior_life.json"),
];
const EMBEDDED_EVENT_FILES: &[&str] = &[
    "youth_core.json",
    "youth_chains.json",
    "youth_life.json",
    "youth_contracts.json",
    "youth_personal.json",
    "senior_life.json",
];
const EMBEDDED_AGENTS: &[&str] = &[include_str!("../../../game-data/agents/agents.json")];
const EMBEDDED_NAMES: &[&str] = &[
    include_str!("../../../game-data/names/fra.json"),
    include_str!("../../../game-data/names/por.json"),
    include_str!("../../../game-data/names/bel.json"),
];

/// Replace the `kind[i]` prefix of a loading error by the file name.
fn name_files(e: String, m: &Manifest) -> String {
    let lists: [(&str, &[String]); 5] = [
        ("clubs", &m.clubs),
        ("competitions", &m.competitions),
        ("names", &m.names),
        ("events", &m.events),
        ("agents", &m.agents),
    ];
    for (kind, files) in lists {
        for (i, f) in files.iter().enumerate() {
            if let Some(rest) = e.strip_prefix(&format!("{kind}[{i}]:")) {
                return format!("{f}:{rest}");
            }
        }
    }
    for (kind, f) in [
        ("balancing", &m.balancing),
        ("international", &m.international),
        ("sponsors", &m.sponsors),
        ("countries", &m.countries),
    ] {
        if let Some(rest) = e.strip_prefix(&format!("{kind}:")) {
            return format!("{f}:{rest}");
        }
    }
    e
}

/// Name comparison key: lower case, no accent, no punctuation or space.
pub fn normalize_name(s: &str) -> String {
    s.to_lowercase()
        .chars()
        .map(|c| match c {
            'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' => 'a',
            'ç' | 'ć' | 'č' => 'c',
            'è' | 'é' | 'ê' | 'ë' | 'ě' => 'e',
            'ì' | 'í' | 'î' | 'ï' => 'i',
            'ñ' => 'n',
            'ò' | 'ó' | 'ô' | 'õ' | 'ö' | 'ø' => 'o',
            'ù' | 'ú' | 'û' | 'ü' => 'u',
            'ý' | 'ÿ' => 'y',
            'š' | 'ś' => 's',
            'ž' | 'ź' => 'z',
            c => c,
        })
        .filter(|c| c.is_alphanumeric())
        .collect()
}

impl GameData {
    /// Embedded data set (fallback for the modules not yet migrated to the
    /// injected data, FOO-20).
    pub fn embedded() -> &'static GameData {
        Self::embedded_arc()
    }

    /// Shared handle on the embedded data set, to inject into an `Engine`.
    pub fn shared() -> std::sync::Arc<GameData> {
        std::sync::Arc::clone(Self::embedded_arc())
    }

    fn embedded_arc() -> &'static std::sync::Arc<GameData> {
        use std::sync::OnceLock;
        static DATA: OnceLock<std::sync::Arc<GameData>> = OnceLock::new();
        DATA.get_or_init(|| std::sync::Arc::new(Self::load_embedded()))
    }

    fn load_embedded() -> GameData {
        {
            GameData::from_json_files(RawFiles {
                clubs: &[
                    include_str!("../../../game-data/clubs/regional_u14.json"),
                    include_str!("../../../game-data/clubs/academy_u16.json"),
                    include_str!("../../../game-data/clubs/senior.json"),
                    include_str!("../../../game-data/clubs/abroad.json"),
                ],
                competitions: &[
                    include_str!("../../../game-data/competitions/regional_u14.json"),
                    include_str!("../../../game-data/competitions/academy_u16.json"),
                    include_str!("../../../game-data/competitions/ligue_pro_1.json"),
                    include_str!("../../../game-data/competitions/ligue_pro_2.json"),
                    include_str!("../../../game-data/competitions/national.json"),
                    include_str!("../../../game-data/competitions/liga_costa_atlantica.json"),
                    include_str!("../../../game-data/competitions/ligue_deux_rives.json"),
                ],
                names: EMBEDDED_NAMES,
                balancing: include_str!("../../../game-data/balancing/default.json"),
                events: EMBEDDED_EVENTS,
                event_files: EMBEDDED_EVENT_FILES,
                agents: EMBEDDED_AGENTS,
                international: include_str!("../../../game-data/international/nations.json"),
                sponsors: include_str!("../../../game-data/sponsors/sponsors.json"),
                countries: include_str!("../../../game-data/countries/countries.json"),
            })
            .expect("embedded game data must be valid")
        }
    }

    /// Load a data folder described by its `manifest.json` (FOO-20). Adding a
    /// competition or a clubs file only takes a data change. Errors cite the
    /// file concerned.
    pub fn from_dir(dir: &std::path::Path) -> Result<GameData, String> {
        let read =
            |rel: &str| std::fs::read_to_string(dir.join(rel)).map_err(|e| format!("{rel}: {e}"));
        let manifest: Manifest = serde_json::from_str(&read(Manifest::FILE)?)
            .map_err(|e| format!("{}: {e}", Manifest::FILE))?;
        let read_all = |files: &[String]| -> Result<Vec<String>, String> {
            files.iter().map(|f| read(f)).collect()
        };
        let clubs = read_all(&manifest.clubs)?;
        let competitions = read_all(&manifest.competitions)?;
        let names = read_all(&manifest.names)?;
        let events = read_all(&manifest.events)?;
        let agents = read_all(&manifest.agents)?;
        let balancing = read(&manifest.balancing)?;
        let international = read(&manifest.international)?;
        let sponsors = read(&manifest.sponsors)?;
        let countries = read(&manifest.countries)?;
        let event_files_r: Vec<&str> = manifest.events.iter().map(String::as_str).collect();
        fn refs(v: &[String]) -> Vec<&str> {
            v.iter().map(String::as_str).collect()
        }
        let (clubs_r, competitions_r, names_r, events_r, agents_r) = (
            refs(&clubs),
            refs(&competitions),
            refs(&names),
            refs(&events),
            refs(&agents),
        );
        GameData::from_json_files(RawFiles {
            clubs: &clubs_r,
            competitions: &competitions_r,
            names: &names_r,
            balancing: &balancing,
            events: &events_r,
            event_files: &event_files_r,
            agents: &agents_r,
            international: &international,
            sponsors: &sponsors,
            countries: &countries,
        })
        .map_err(|e| name_files(e, &manifest))
    }

    pub fn from_json_files(raw: RawFiles<'_>) -> Result<GameData, String> {
        let mut clubs = Vec::new();
        let mut sources = Vec::new();
        let mut excluded_names = Vec::new();
        for (i, c) in raw.clubs.iter().enumerate() {
            let f: ClubsFile = serde_json::from_str(c).map_err(|e| format!("clubs[{i}]: {e}"))?;
            clubs.extend(f.clubs);
            sources.extend(f.sources);
            excluded_names.extend(f.excluded_names);
        }
        let mut competitions = Vec::new();
        for (i, c) in raw.competitions.iter().enumerate() {
            competitions.push(
                serde_json::from_str::<CompetitionDef>(c)
                    .map_err(|e| format!("competitions[{i}]: {e}"))?,
            );
        }
        let competition = competitions
            .first()
            .cloned()
            .ok_or("at least one competition")?;
        let mut names = Vec::new();
        for (i, n) in raw.names.iter().enumerate() {
            names.push(
                serde_json::from_str::<NamesFile>(n).map_err(|e| format!("names[{i}]: {e}"))?,
            );
        }
        let balancing: Balancing =
            serde_json::from_str(raw.balancing).map_err(|e| format!("balancing: {e}"))?;
        let mut events = Vec::new();
        for (i, e) in raw.events.iter().enumerate() {
            let file = raw
                .event_files
                .get(i)
                .map(|f| f.to_string())
                .unwrap_or_else(|| format!("events[{i}]"));
            let f: EventsFile = serde_json::from_str(e).map_err(|err| format!("{file}: {err}"))?;
            events.extend(f.events.into_iter().map(|mut ev| {
                ev.source = file.clone();
                ev
            }));
        }
        let mut agents = Vec::new();
        for (i, a) in raw.agents.iter().enumerate() {
            let f: AgentsFile =
                serde_json::from_str(a).map_err(|err| format!("agents[{i}]: {err}"))?;
            agents.extend(f.agents);
        }
        let international: InternationalFile =
            serde_json::from_str(raw.international).map_err(|e| format!("international: {e}"))?;
        let sponsors: SponsorsFile =
            serde_json::from_str(raw.sponsors).map_err(|e| format!("sponsors: {e}"))?;
        let countries: CountriesFile =
            serde_json::from_str(raw.countries).map_err(|e| format!("countries: {e}"))?;
        let mut fingerprint = Vec::new();
        for s in raw
            .clubs
            .iter()
            .chain(raw.competitions.iter())
            .chain([&raw.balancing])
        {
            fingerprint.extend_from_slice(s.as_bytes());
        }
        for s in raw
            .names
            .iter()
            .chain(raw.events.iter())
            .chain(raw.agents.iter())
            .chain([&raw.international, &raw.sponsors])
        {
            fingerprint.extend_from_slice(s.as_bytes());
        }
        let data = GameData {
            clubs,
            sources,
            excluded_names,
            competition,
            competitions,
            names,
            balancing,
            events,
            agents,
            international,
            sponsors,
            countries: countries.countries,
            // The countries file is left out of the fingerprint on purpose: it does
            // not affect the simulation, and adding it would change the data
            // version of every existing save.
            version: format!("data-{:016x}", fnv1a(&fingerprint)),
        };
        let problems = data.validate();
        if problems.is_empty() {
            Ok(data)
        } else {
            Err(problems.join("\n"))
        }
    }

    /// Structural validation (references, ranges, unique ids). Returns a list
    /// of human-readable problems, empty if the data set is valid.
    pub fn competition_def(&self, id: &str) -> &CompetitionDef {
        self.competitions
            .iter()
            .find(|c| c.id == id)
            .unwrap_or(&self.competition)
    }

    pub fn validate(&self) -> Vec<String> {
        let mut p = Vec::new();
        let mut ids = std::collections::BTreeSet::new();
        for comp in &self.competitions {
            if !ids.insert(&comp.id) {
                p.push(format!("competition '{}' defined twice", comp.id));
            }
            if comp.clubs.len() < 2 {
                p.push(format!(
                    "competition '{}' needs at least two clubs",
                    comp.id
                ));
            }
            for key in &comp.clubs {
                if !self.clubs.iter().any(|c| &c.key == key) {
                    p.push(format!(
                        "competition '{}' references unknown club '{key}'",
                        comp.id
                    ));
                }
            }
        }
        let mut keys = std::collections::BTreeSet::new();
        for c in &self.clubs {
            if !keys.insert(&c.key) {
                p.push(format!("club '{}' defined twice", c.key));
            }
        }
        for c in &self.clubs {
            for (label, v) in [
                ("reputation", c.reputation),
                ("facilities", c.facilities),
                ("squad_level", c.squad_level),
                ("coach.quality", c.coach.quality),
                ("coach.youth_trust", c.coach.youth_trust),
            ] {
                if !(0.0..=100.0).contains(&v) {
                    p.push(format!("club {}: {label} out of range ({v})", c.key));
                }
            }
        }
        if self
            .names
            .iter()
            .all(|n| n.first_names.is_empty() || n.last_names.is_empty())
        {
            p.push("names: need at least one non-empty name pool".into());
        }
        for c in &self.clubs {
            if let Some(parent) = &c.parent {
                if !self.clubs.iter().any(|x| &x.key == parent) {
                    p.push(format!("club '{}': unknown parent '{parent}'", c.key));
                }
            }
        }
        let mut names = std::collections::BTreeSet::new();
        for c in &self.clubs {
            if !names.insert(&c.name) {
                p.push(format!("club name '{}' used twice", c.name));
            }
        }
        let tiers: Vec<&CompetitionDef> = self.competitions.iter().filter(|c| c.tier > 0).collect();
        for comp in &self.competitions {
            for key in &comp.clubs {
                if let Some(club) = self.clubs.iter().find(|c| &c.key == key) {
                    if club.country != comp.country {
                        p.push(format!(
                            "club '{}' ({}) plays in '{}' ({})",
                            club.key, club.country, comp.id, comp.country
                        ));
                    }
                }
            }
        }
        for c in &tiers {
            if tiers
                .iter()
                .filter(|x| x.country == c.country && x.tier == c.tier)
                .count()
                > 1
            {
                p.push(format!(
                    "two competitions at tier {} in {}",
                    c.tier, c.country
                ));
            }
            if let Some(below) = tiers
                .iter()
                .find(|x| x.country == c.country && x.tier == c.tier + 1)
            {
                if c.relegated != below.promoted {
                    p.push(format!(
                        "competitions '{}' and '{}': relegated and promoted counts differ",
                        c.id, below.id
                    ));
                }
            } else if c.relegated > 0 {
                p.push(format!("competition '{}' relegates into nothing", c.id));
            }
            if c.tier == 1 && c.promoted > 0 {
                p.push(format!(
                    "competition '{}' promotes above the top tier",
                    c.id
                ));
            }
            if (c.promoted + c.relegated) as usize >= c.clubs.len() {
                p.push(format!("competition '{}': too many moving clubs", c.id));
            }
        }
        let intl = &self.international;
        let mut codes = std::collections::BTreeSet::new();
        for n in &intl.nations {
            if !codes.insert(&n.code) {
                p.push(format!("nation '{}' defined twice", n.code));
            }
        }
        for t in &intl.tournaments {
            if t.nations.len() != 8 {
                p.push(format!("tournament '{}' needs 8 nations", t.id));
            }
            if t.every == 0 {
                p.push(format!("tournament '{}': every must be > 0", t.id));
            }
            for c in &t.nations {
                if !codes.contains(c) {
                    p.push(format!("tournament '{}': unknown nation '{c}'", t.id));
                }
            }
        }
        let mut brands = std::collections::BTreeSet::new();
        for b in &self.sponsors.brands {
            if !brands.insert(&b.id) {
                p.push(format!("brand '{}' defined twice", b.id));
            }
            if !(0.0..=100.0).contains(&b.min_attention) {
                p.push(format!("brand '{}': min_attention out of range", b.id));
            }
        }
        let mut agent_ids = std::collections::BTreeSet::new();
        for a in &self.agents {
            if !agent_ids.insert(&a.id) {
                p.push(format!("agent '{}' defined twice", a.id));
            }
            for (label, v) in [
                ("network", a.network),
                ("negotiation", a.negotiation),
                ("reputation", a.reputation),
            ] {
                if v > 100 {
                    p.push(format!("agent {}: {label} out of range ({v})", a.id));
                }
            }
            if a.fee_percent > 20 {
                p.push(format!("agent {}: fee above 20 %", a.id));
            }
        }
        for e in &self.events {
            for c in &e.choices {
                for eff in &c.effects {
                    if let crate::narrative::Effect::HireAgent { agent } = eff {
                        if !self.agents.iter().any(|a| &a.id == agent) {
                            p.push(format!("event '{}': unknown agent '{agent}'", e.id));
                        }
                    }
                }
            }
        }
        p.extend(self.validate_countries());
        p.extend(self.validate_senior_pyramid());
        p.extend(crate::narrative::validate_events(&self.events));
        p
    }

    /// Senior divisions and clubs (FOO-10): real sizes, sourced real cities,
    /// unique stable identities, no reuse of an official club name, and a
    /// season that fits the calendar.
    fn validate_senior_pyramid(&self) -> Vec<String> {
        /// Longest season the calendar accepts (match weeks plus the closing one).
        const MAX_SEASON_WEEKS: usize = 52;
        let mut p = Vec::new();
        let window = self.international.window_week as usize;
        if !(1..=MAX_SEASON_WEEKS).contains(&window) {
            p.push(format!(
                "international: window_week {window} is outside the calendar (1 to {MAX_SEASON_WEEKS})"
            ));
        }
        let norm = |s: &str| normalize_name(s);
        let mut source_ids = std::collections::BTreeSet::new();
        for s in &self.sources {
            if !source_ids.insert(s.id.as_str()) {
                p.push(format!("source '{}' defined twice", s.id));
            }
            if !s.url.starts_with("https://") || s.consulted.len() != 10 {
                p.push(format!(
                    "source '{}': needs an https url and a consulted date",
                    s.id
                ));
            }
        }
        let excluded: std::collections::BTreeSet<String> =
            self.excluded_names.iter().map(|n| norm(n)).collect();
        let mut senior_keys = std::collections::BTreeSet::new();
        for comp in self.competitions.iter().filter(|c| c.tier > 0) {
            senior_keys.extend(comp.clubs.iter().map(String::as_str));
            if comp.official_size == 0 {
                p.push(format!(
                    "competition '{}': official_size is required",
                    comp.id
                ));
            } else if comp.clubs.len() != comp.official_size as usize {
                p.push(format!(
                    "competition '{}': {} clubs, the reference season has {}",
                    comp.id,
                    comp.clubs.len(),
                    comp.official_size
                ));
            }
            if comp.reference_season.is_empty() {
                p.push(format!(
                    "competition '{}': reference_season is required",
                    comp.id
                ));
            }
            match &comp.source {
                Some(s) if source_ids.contains(s.as_str()) => {}
                other => p.push(format!(
                    "competition '{}': unknown source {other:?}",
                    comp.id
                )),
            }
            let weeks =
                crate::calendar::season_weeks(comp, &[self.international.window_week]) as usize;
            if weeks > MAX_SEASON_WEEKS {
                p.push(format!(
                    "competition '{}': a season takes {weeks} weeks (max {MAX_SEASON_WEEKS})",
                    comp.id
                ));
            }
            // Within a division a colour scheme and a short name identify one club.
            let mut schemes = std::collections::BTreeSet::new();
            let mut shorts = std::collections::BTreeSet::new();
            for c in comp
                .clubs
                .iter()
                .filter_map(|k| self.clubs.iter().find(|c| &c.key == k))
            {
                let scheme = (
                    c.primary_color.to_lowercase(),
                    c.secondary_color.to_lowercase(),
                );
                if !schemes.insert(scheme) {
                    p.push(format!(
                        "competition '{}': club '{}' reuses a colour scheme",
                        comp.id, c.key
                    ));
                }
                if !shorts.insert(c.short_name.to_uppercase()) {
                    p.push(format!(
                        "competition '{}': short name '{}' used twice",
                        comp.id, c.short_name
                    ));
                }
            }
        }
        let mut names = std::collections::BTreeSet::new();
        for c in self
            .clubs
            .iter()
            .filter(|c| senior_keys.contains(c.key.as_str()))
        {
            match &c.source {
                Some(s) if source_ids.contains(s.as_str()) => {}
                other => p.push(format!("club '{}': unknown city source {other:?}", c.key)),
            }
            if c.city.trim().is_empty() {
                p.push(format!("club '{}': a real city is required", c.key));
            }
            if excluded.contains(&norm(&c.name)) {
                p.push(format!(
                    "club '{}': '{}' is an official club name",
                    c.key, c.name
                ));
            }
            if !names.insert(norm(&c.name)) {
                p.push(format!(
                    "club '{}': name '{}' too close to another club",
                    c.key, c.name
                ));
            }
            if c.key.is_empty()
                || !c
                    .key
                    .chars()
                    .all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '_')
            {
                p.push(format!("club '{}': key must be lower snake_case", c.key));
            }
        }
        p
    }

    /// `countries.json` (FOO-20): well-formed, unique codes, each known as a
    /// nation, and every country code of clubs, competitions and name pools
    /// declared in it.
    fn validate_countries(&self) -> Vec<String> {
        const FILE: &str = "countries/countries.json";
        let mut p = Vec::new();
        if self.countries.is_empty() {
            p.push(format!("{FILE}: no country defined"));
        }
        let mut codes = std::collections::BTreeSet::new();
        for c in &self.countries {
            if c.code.len() != 3 || !c.code.bytes().all(|b| b.is_ascii_uppercase()) {
                p.push(format!(
                    "{FILE}: invalid country code '{}' (3 uppercase letters expected)",
                    c.code
                ));
            } else if !self.international.nations.iter().any(|n| n.code == c.code) {
                p.push(format!(
                    "{FILE}: unknown country code '{}' (not a nation of international/nations.json)",
                    c.code
                ));
            }
            if !codes.insert(c.code.as_str()) {
                p.push(format!("{FILE}: country '{}' defined twice", c.code));
            }
            if c.name_key.is_empty() {
                p.push(format!("{FILE}: country '{}' has no name_key", c.code));
            }
        }
        let mut used: Vec<(String, &str)> = Vec::new();
        used.extend(
            self.clubs
                .iter()
                .map(|c| (format!("club '{}'", c.key), c.country.as_str())),
        );
        used.extend(
            self.competitions
                .iter()
                .map(|c| (format!("competition '{}'", c.id), c.country.as_str())),
        );
        used.extend(
            self.names
                .iter()
                .map(|n| ("name pool".to_string(), n.nationality.as_str())),
        );
        for (what, code) in used {
            if !codes.contains(code) {
                p.push(format!("{what}: country '{code}' missing from {FILE}"));
            }
        }
        p
    }
}

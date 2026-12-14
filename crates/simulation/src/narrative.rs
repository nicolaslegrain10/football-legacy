//! Data-driven narrative engine.
//!
//! Events live in `game-data/events/*.json`. The engine evaluates trigger
//! conditions, binds characters, applies choice effects and schedules
//! follow-up events. No text lives here: only localisation keys + params.

use crate::rng::Rng;
use crate::state::{abs_week, GameState};
use fl_domain::career::JournalEntry;
use fl_domain::contracts::{EventChoiceView, EventOutcomeView, EventView};
use fl_domain::player::Position;
use fl_domain::{Attr, PlayerId};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

// ---------------------------------------------------------------------------
// Definitions (data)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Op {
    Lt,
    Le,
    Gt,
    Ge,
    Eq,
}

impl Op {
    fn test(self, a: f32, b: f32) -> bool {
        match self {
            Op::Lt => a < b,
            Op::Le => a <= b,
            Op::Gt => a > b,
            Op::Ge => a >= b,
            Op::Eq => (a - b).abs() < 1e-4,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum StatKey {
    Fatigue,
    Form,
    Morale,
    Motivation,
    Confidence,
    CoachConfidence,
    Cohesion,
    ReputationLocal,
    School,
    Family,
    ScoutInterest,
    SeasonGoals,
    SeasonAppearances,
    SeasonStarts,
    /// Savings in thousands of euros (lot 13).
    Savings,
    /// Press attention 0..100, read-only (lot 13).
    MediaAttention,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum LastMatchMetric {
    Rating,
    Goals,
    Minutes,
    Started,
    Won,
    /// Goals for minus goals against, from the character's team perspective.
    GoalDifference,
    YellowCards,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Condition {
    AgeBetween {
        min: u8,
        max: u8,
    },
    WeekBetween {
        min: u8,
        max: u8,
    },
    Stat {
        stat: StatKey,
        op: Op,
        value: f32,
    },
    Attr {
        attr: Attr,
        op: Op,
        value: f32,
    },
    Flag {
        flag: String,
    },
    NotFlag {
        flag: String,
    },
    Relationship {
        character: String,
        op: Op,
        value: f32,
    },
    LastMatch {
        metric: LastMatchMetric,
        op: Op,
        value: f32,
    },
    BenchedStreak {
        min: u8,
    },
    /// The character's last match was played at most `weeks` weeks ago (this season).
    LastMatchWithin {
        weeks: u8,
    },
    Position {
        positions: Vec<Position>,
    },
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Effect {
    Stat {
        stat: StatKey,
        delta: f32,
    },
    Attr {
        attr: Attr,
        delta: f32,
    },
    Potential {
        delta: f32,
    },
    Relationship {
        character: String,
        #[serde(default)]
        affinity: f32,
        #[serde(default)]
        trust: f32,
        #[serde(default)]
        memory: Option<String>,
    },
    SetFlag {
        flag: String,
    },
    ClearFlag {
        flag: String,
    },
    Journal {
        key: String,
        #[serde(default = "one_u8")]
        importance: u8,
    },
    TrainingBonus {
        multiplier: f32,
    },
    Rest {
        weeks: u8,
    },
    /// Academy trial day: the engine evaluates the character and sets
    /// `academy_admitted` or `academy_rejected`.
    AcademyTrial {
        #[serde(default)]
        bonus: f32,
    },
    /// Hire an agent from `game-data/agents` (lot 9).
    HireAgent {
        agent: String,
    },
}

fn one_u8() -> u8 {
    1
}
fn one_f32() -> f32 {
    1.0
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CharacterRole {
    /// Any squad mate.
    Teammate,
    /// Squad mate with the lowest form.
    StrugglingTeammate,
    /// Squad mate with highest affinity.
    ClosestTeammate,
    /// Best squad mate competing for the same position.
    PositionRival,
    /// Squad mate with best overall.
    BestTeammate,
    /// The character's rival, wherever he plays (lot 13).
    Rival,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct FollowUp {
    pub event: String,
    pub in_weeks: u8,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct ChoiceDef {
    pub id: String,
    pub text_key: String,
    pub outcome_key: String,
    #[serde(default)]
    pub conditions: Vec<Condition>,
    #[serde(default)]
    pub effects: Vec<Effect>,
    #[serde(default)]
    pub follow_ups: Vec<FollowUp>,
}

/// Contextual variant of an event (FOO-52): its own title and text, and
/// optionally its own choices. It is only drawn when its conditions hold.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct VariantDef {
    pub id: String,
    #[serde(default)]
    pub conditions: Vec<Condition>,
    #[serde(default = "one_f32")]
    pub weight: f32,
    /// Falls back to the event's own title.
    #[serde(default)]
    pub title_key: Option<String>,
    pub text_key: String,
    /// When non empty, replaces the choices of the event (RG2).
    #[serde(default)]
    pub choices: Vec<ChoiceDef>,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct EventDef {
    pub id: String,
    pub version: u32,
    pub category: String,
    #[serde(default)]
    pub priority: u8,
    #[serde(default = "one_f32")]
    pub weight: f32,
    #[serde(default)]
    pub cooldown_weeks: u16,
    #[serde(default)]
    pub max_occurrences: Option<u16>,
    /// Only reachable as a follow-up of another event.
    #[serde(default)]
    pub follow_up_only: bool,
    #[serde(default)]
    pub conditions: Vec<Condition>,
    #[serde(default)]
    pub characters: BTreeMap<String, CharacterRole>,
    pub title_key: String,
    pub text_key: String,
    pub choices: Vec<ChoiceDef>,
    /// Contextual variants, drawn at activation (FOO-52).
    #[serde(default)]
    pub variants: Vec<VariantDef>,
    #[serde(default)]
    pub tags: Vec<String>,
    /// Data file the event comes from (filled by the loader, not stored).
    #[serde(skip)]
    pub source: String,
}

impl EventDef {
    fn variant(&self, id: Option<&str>) -> Option<&VariantDef> {
        let id = id?;
        self.variants.iter().find(|v| v.id == id)
    }

    /// Title key, text key and choices actually shown for `variant`.
    fn shown(&self, variant: Option<&str>) -> (&str, &str, &[ChoiceDef]) {
        match self.variant(variant) {
            Some(v) => (
                v.title_key.as_deref().unwrap_or(&self.title_key),
                &v.text_key,
                if v.choices.is_empty() {
                    &self.choices
                } else {
                    &v.choices
                },
            ),
            None => (&self.title_key, &self.text_key, &self.choices),
        }
    }

    /// Every localisation key the event (variants included) refers to.
    pub fn localisation_keys(&self) -> Vec<String> {
        let mut k = vec![self.title_key.clone(), self.text_key.clone()];
        let mut choices: Vec<&ChoiceDef> = self.choices.iter().collect();
        for v in &self.variants {
            k.extend(v.title_key.clone());
            k.push(v.text_key.clone());
            choices.extend(v.choices.iter());
        }
        for c in choices {
            k.push(c.text_key.clone());
            k.push(c.outcome_key.clone());
        }
        k
    }
}

pub fn validate_events(events: &[EventDef]) -> Vec<String> {
    let mut p = Vec::new();
    let mut ids = std::collections::BTreeSet::new();
    for e in events {
        if !ids.insert(e.id.clone()) {
            p.push(format!("event '{}' defined twice", e.id));
        }
        if e.choices.is_empty() {
            p.push(format!("event '{}' has no choice", e.id));
        }
        let mut cids = std::collections::BTreeSet::new();
        for c in &e.choices {
            if !cids.insert(&c.id) {
                p.push(format!("event '{}': duplicate choice '{}'", e.id, c.id));
            }
            for eff in &c.effects {
                if let Effect::Relationship { character, .. } = eff {
                    if !e.characters.contains_key(character) {
                        p.push(format!(
                            "event '{}': effect references unbound character '{}'",
                            e.id, character
                        ));
                    }
                }
            }
        }
        let mut vids = std::collections::BTreeSet::new();
        for v in &e.variants {
            if !vids.insert(&v.id) {
                p.push(format!("event '{}': duplicate variant '{}'", e.id, v.id));
            }
            if v.weight <= 0.0 {
                p.push(format!(
                    "event '{}': variant '{}' weight must be > 0",
                    e.id, v.id
                ));
            }
            let mut vc = std::collections::BTreeSet::new();
            for c in &v.choices {
                if !vc.insert(&c.id) {
                    p.push(format!(
                        "event '{}': variant '{}': duplicate choice '{}'",
                        e.id, v.id, c.id
                    ));
                }
                for eff in &c.effects {
                    if let Effect::Relationship { character, .. } = eff {
                        if !e.characters.contains_key(character) {
                            p.push(format!(
                                "event '{}': variant '{}' references unbound character '{}'",
                                e.id, v.id, character
                            ));
                        }
                    }
                }
            }
        }
        // Every event declares the ages it was written for (FOO-33).
        let max_age = e.conditions.iter().find_map(|c| match c {
            Condition::AgeBetween { max, .. } => Some(*max),
            _ => None,
        });
        let has_tag = |t: &str| e.tags.iter().any(|x| x == t);
        if max_age.is_none() && !has_tag("any_age") {
            p.push(format!(
                "{}: event '{}' needs an age_between condition or the any_age tag",
                e.source, e.id
            ));
        }
        // Events written for teenagers must not reach adult careers.
        if has_tag("youth_only") && max_age.map(|m| m > 21).unwrap_or(true) {
            p.push(format!(
                "{}: event '{}': youth_only needs an age limit of 21 or less",
                e.source, e.id
            ));
        }
        if e.weight <= 0.0 && !e.follow_up_only {
            p.push(format!("event '{}': weight must be > 0", e.id));
        }
    }
    for e in events {
        for c in e
            .choices
            .iter()
            .chain(e.variants.iter().flat_map(|v| v.choices.iter()))
        {
            for f in &c.follow_ups {
                match events.iter().find(|x| x.id == f.event) {
                    None => p.push(format!(
                        "event '{}': follow-up '{}' does not exist",
                        e.id, f.event
                    )),
                    Some(target) => {
                        for k in target.characters.keys() {
                            if !e.characters.contains_key(k) {
                                p.push(format!(
                                    "follow-up '{}' needs character '{}' not bound by '{}'",
                                    target.id, k, e.id
                                ));
                            }
                        }
                    }
                }
            }
        }
    }
    p
}

// ---------------------------------------------------------------------------
// Runtime state (saved)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct ActiveEvent {
    pub id: String,
    pub bindings: BTreeMap<String, PlayerId>,
    /// Variant drawn at activation, `None` for the base version (FOO-52).
    #[serde(default)]
    pub variant: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ScheduledEvent {
    pub event: String,
    pub due_abs_week: u32,
    pub bindings: BTreeMap<String, PlayerId>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct NarrativeState {
    pub active: Option<ActiveEvent>,
    pub scheduled: Vec<ScheduledEvent>,
    pub counts: BTreeMap<String, u16>,
    pub last_seen: BTreeMap<String, u32>,
    pub last_category: BTreeMap<String, u32>,
    pub last_outcome: Option<EventOutcomeView>,
    /// Last variant shown per event, so that it is not repeated (FOO-52).
    #[serde(default)]
    pub last_variant: BTreeMap<String, String>,
    /// Times each text (`text_key`, variant included) was shown (FOO-52).
    #[serde(default)]
    pub text_counts: BTreeMap<String, u16>,
}

// ---------------------------------------------------------------------------
// Evaluation
// ---------------------------------------------------------------------------

pub fn stat_value(s: &GameState, k: StatKey) -> f32 {
    let p = s.protagonist();
    let st = &p.state;
    match k {
        StatKey::Fatigue => st.fatigue,
        StatKey::Form => st.form,
        StatKey::Morale => st.morale,
        StatKey::Motivation => st.motivation,
        StatKey::Confidence => st.confidence,
        StatKey::CoachConfidence => st.coach_confidence,
        StatKey::Cohesion => st.cohesion,
        StatKey::ReputationLocal => st.reputation_local,
        StatKey::School => s.career.school,
        StatKey::Family => s.career.family,
        StatKey::ScoutInterest => s.career.scout_interest,
        StatKey::SeasonGoals => p.season.goals as f32,
        StatKey::SeasonAppearances => p.season.appearances as f32,
        StatKey::SeasonStarts => p.season.starts as f32,
        StatKey::Savings => s.career.finances.savings as f32 / 1000.0,
        StatKey::MediaAttention => crate::life::media_attention(s),
    }
}

pub fn apply_stat(s: &mut GameState, k: StatKey, delta: f32) {
    let clamp = |v: f32| v.clamp(0.0, 100.0);
    match k {
        StatKey::School => s.career.school = clamp(s.career.school + delta),
        StatKey::Family => s.career.family = clamp(s.career.family + delta),
        StatKey::ScoutInterest => s.career.scout_interest = clamp(s.career.scout_interest + delta),
        StatKey::SeasonGoals
        | StatKey::SeasonAppearances
        | StatKey::SeasonStarts
        | StatKey::MediaAttention => {}
        StatKey::Savings => s.career.finances.savings += (delta * 1000.0) as i64,
        _ => {
            let st = &mut s.protagonist_mut().state;
            let field = match k {
                StatKey::Fatigue => &mut st.fatigue,
                StatKey::Form => &mut st.form,
                StatKey::Morale => &mut st.morale,
                StatKey::Motivation => &mut st.motivation,
                StatKey::Confidence => &mut st.confidence,
                StatKey::CoachConfidence => &mut st.coach_confidence,
                StatKey::Cohesion => &mut st.cohesion,
                _ => &mut st.reputation_local,
            };
            *field = clamp(*field + delta);
        }
    }
}

fn substitute(text: &str, bindings: &BTreeMap<String, PlayerId>) -> String {
    let mut out = text.to_string();
    for (k, id) in bindings {
        out = out.replace(&format!("{{{k}}}"), &id.to_string());
    }
    out
}

fn condition_holds(s: &GameState, c: &Condition, b: &BTreeMap<String, PlayerId>) -> bool {
    let p = s.protagonist();
    match c {
        Condition::AgeBetween { min, max } => (*min..=*max).contains(&p.age),
        Condition::WeekBetween { min, max } => (*min..=*max).contains(&s.date.week),
        Condition::Stat { stat, op, value } => op.test(stat_value(s, *stat), *value),
        Condition::Attr { attr, op, value } => op.test(p.attributes.get(*attr), *value),
        Condition::Flag { flag } => s.career.has_flag(&substitute(flag, b)),
        Condition::NotFlag { flag } => !s.career.has_flag(&substitute(flag, b)),
        Condition::Relationship {
            character,
            op,
            value,
        } => match b.get(character) {
            Some(id) => {
                let aff = s
                    .career
                    .relationships
                    .get(id)
                    .map(|r| r.affinity)
                    .unwrap_or(0.0);
                op.test(aff, *value)
            }
            None => false,
        },
        Condition::LastMatch { metric, op, value } => {
            let Some(r) = &s.last_report else {
                return false;
            };
            let line = r.lines.iter().find(|l| l.player == s.career.player);
            let v = match metric {
                LastMatchMetric::Rating => line.map(|l| l.rating).unwrap_or(0.0),
                LastMatchMetric::Goals => line.map(|l| l.goals as f32).unwrap_or(0.0),
                LastMatchMetric::Minutes => line.map(|l| l.minutes as f32).unwrap_or(0.0),
                LastMatchMetric::Started => line.map(|l| l.started as u8 as f32).unwrap_or(0.0),
                LastMatchMetric::Won | LastMatchMetric::GoalDifference => {
                    // The character's side (his club or his national team).
                    let home = match line.and_then(|l| l.side) {
                        Some(side) => side == fl_domain::matchday::Side::Home,
                        None => r.home == s.club,
                    };
                    let (gf, ga) = if home {
                        (r.home_goals, r.away_goals)
                    } else {
                        (r.away_goals, r.home_goals)
                    };
                    if *metric == LastMatchMetric::Won {
                        (gf > ga) as u8 as f32
                    } else {
                        gf as f32 - ga as f32
                    }
                }
                LastMatchMetric::YellowCards => line.map(|l| l.yellow_cards as f32).unwrap_or(0.0),
            };
            op.test(v, *value)
        }
        Condition::BenchedStreak { min } => s.career.benched_streak >= *min,
        Condition::LastMatchWithin { weeks } => s
            .last_report
            .as_ref()
            .map(|r| s.date.week.saturating_sub(r.week) <= *weeks)
            .unwrap_or(false),
        Condition::Position { positions } => positions.contains(&p.position),
    }
}

fn bind_characters(
    s: &GameState,
    def: &EventDef,
    rng: &mut Rng,
    preset: &BTreeMap<String, PlayerId>,
) -> Option<BTreeMap<String, PlayerId>> {
    let me = s.career.player;
    let mates: Vec<PlayerId> = s
        .club_ref()
        .squad
        .iter()
        .copied()
        .filter(|id| *id != me)
        .collect();
    let mut out = preset.clone();
    for (name, role) in &def.characters {
        if out.contains_key(name) {
            continue;
        }
        if *role == CharacterRole::Rival {
            out.insert(name.clone(), crate::life::rival_id(s)?);
            continue;
        }
        let used: Vec<PlayerId> = out.values().copied().collect();
        let pool: Vec<PlayerId> = mates
            .iter()
            .copied()
            .filter(|m| !used.contains(m))
            .collect();
        if pool.is_empty() {
            return None;
        }
        let pl = |id: &PlayerId| &s.players[id];
        let chosen = match role {
            CharacterRole::Teammate => *rng.pick(&pool)?,
            CharacterRole::StrugglingTeammate => *pool
                .iter()
                .min_by(|a, b| pl(a).state.form.total_cmp(&pl(b).state.form).then(a.cmp(b)))?,
            CharacterRole::ClosestTeammate => *pool.iter().max_by(|a, b| {
                let fa = s
                    .career
                    .relationships
                    .get(a)
                    .map(|r| r.affinity)
                    .unwrap_or(0.0);
                let fb = s
                    .career
                    .relationships
                    .get(b)
                    .map(|r| r.affinity)
                    .unwrap_or(0.0);
                fa.total_cmp(&fb).then(b.cmp(a))
            })?,
            CharacterRole::PositionRival => {
                let my_pos = s.protagonist().position;
                let same: Vec<PlayerId> = pool
                    .iter()
                    .copied()
                    .filter(|id| pl(id).position == my_pos)
                    .collect();
                *same
                    .iter()
                    .max_by(|a, b| pl(a).overall().total_cmp(&pl(b).overall()).then(b.cmp(a)))?
            }
            // Bound above, before the squad pool.
            CharacterRole::Rival => return None,
            CharacterRole::BestTeammate => *pool
                .iter()
                .max_by(|a, b| pl(a).overall().total_cmp(&pl(b).overall()).then(b.cmp(a)))?,
        };
        out.insert(name.clone(), chosen);
    }
    Some(out)
}

fn event_eligible(s: &GameState, def: &EventDef, now: u32) -> bool {
    if def.follow_up_only {
        return false;
    }
    let n = &s.narrative;
    if let Some(max) = def.max_occurrences {
        if n.counts.get(&def.id).copied().unwrap_or(0) >= max {
            return false;
        }
    }
    if let Some(last) = n.last_seen.get(&def.id) {
        if now < last + def.cooldown_weeks as u32 {
            return false;
        }
    }
    true
}

/// Whether event `id` could be drawn this week: not a follow-up, out of its
/// cooldown and occurrence cap, and every trigger condition holds.
pub fn can_fire(s: &GameState, id: &str) -> bool {
    let data = crate::data::GameData::embedded();
    let Some(def) = data.events.iter().find(|e| e.id == id) else {
        return false;
    };
    event_eligible(s, def, abs_week(s.date))
        && def
            .conditions
            .iter()
            .all(|c| condition_holds(s, c, &BTreeMap::new()))
}

/// Called at the start of each week. Picks at most one event (due follow-ups first).
pub fn roll_weekly_event(s: &mut GameState) {
    if s.narrative.active.is_some() {
        return;
    }
    let data = crate::data::GameData::embedded();
    let now = abs_week(s.date);
    let mut rng = Rng::stream(
        s.seed,
        "narrative",
        &[s.date.season as u64, s.date.week as u64],
    );

    // 1. Due follow-ups (oldest first).
    if let Some(pos) = s
        .narrative
        .scheduled
        .iter()
        .position(|e| e.due_abs_week <= now)
    {
        let sch = s.narrative.scheduled.remove(pos);
        if let Some(def) = data.events.iter().find(|e| e.id == sch.event) {
            if def
                .conditions
                .iter()
                .all(|c| condition_holds(s, c, &sch.bindings))
            {
                if let Some(b) = bind_characters(s, def, &mut rng, &sch.bindings) {
                    activate(s, def, b, now, &mut rng);
                    return;
                }
            }
        }
    }

    // 2. Regular events.
    if !rng.chance(data.balancing.narrative.weekly_event_chance) {
        return;
    }
    let cat_cd = data.balancing.narrative.category_cooldown_weeks as u32;
    let mut candidates: Vec<(&EventDef, BTreeMap<String, PlayerId>)> = Vec::new();
    for def in &data.events {
        if !event_eligible(s, def, now) {
            continue;
        }
        if let Some(lc) = s.narrative.last_category.get(&def.category) {
            if now < lc + cat_cd {
                continue;
            }
        }
        let Some(b) = bind_characters(s, def, &mut rng, &BTreeMap::new()) else {
            continue;
        };
        if def.conditions.iter().all(|c| condition_holds(s, c, &b)) {
            candidates.push((def, b));
        }
    }
    if candidates.is_empty() {
        return;
    }
    let top = candidates
        .iter()
        .map(|(d, _)| d.priority)
        .max()
        .unwrap_or(0);
    // Higher priority tier strongly preferred but not exclusive.
    let weights: Vec<f32> = candidates
        .iter()
        .map(|(d, _)| d.weight * if d.priority == top { 4.0 } else { 1.0 })
        .collect();
    if let Some(i) = rng.weighted_index(&weights) {
        let (def, b) = candidates.swap_remove(i);
        activate(s, def, b, now, &mut rng);
    }
}

/// Draws the variant to show (FOO-52): among the variants whose conditions
/// hold, by weight, leaving out the one seen last time unless it is the only
/// one left (RG1). `None` when no variant is eligible: the base version shows.
fn pick_variant(
    s: &GameState,
    def: &EventDef,
    bindings: &BTreeMap<String, PlayerId>,
    rng: &mut Rng,
) -> Option<String> {
    let eligible: Vec<&VariantDef> = def
        .variants
        .iter()
        .filter(|v| v.conditions.iter().all(|c| condition_holds(s, c, bindings)))
        .collect();
    let last = s.narrative.last_variant.get(&def.id);
    let fresh: Vec<&VariantDef> = eligible
        .iter()
        .copied()
        .filter(|v| Some(&v.id) != last)
        .collect();
    let pool = if fresh.is_empty() { eligible } else { fresh };
    let weights: Vec<f32> = pool.iter().map(|v| v.weight).collect();
    let i = rng.weighted_index(&weights)?;
    Some(pool[i].id.clone())
}

fn activate(
    s: &mut GameState,
    def: &EventDef,
    bindings: BTreeMap<String, PlayerId>,
    now: u32,
    rng: &mut Rng,
) {
    let variant = pick_variant(s, def, &bindings, rng);
    let text_key = def.shown(variant.as_deref()).1.to_string();
    *s.narrative.text_counts.entry(text_key).or_default() += 1;
    match &variant {
        Some(v) => {
            s.narrative.last_variant.insert(def.id.clone(), v.clone());
        }
        None => {
            s.narrative.last_variant.remove(&def.id);
        }
    }
    *s.narrative.counts.entry(def.id.clone()).or_default() += 1;
    s.narrative.last_seen.insert(def.id.clone(), now);
    s.narrative.last_category.insert(def.category.clone(), now);
    s.narrative.active = Some(ActiveEvent {
        id: def.id.clone(),
        bindings,
        variant,
    });
}

/// Force an event (used for scripted beats such as the first week).
pub fn trigger(s: &mut GameState, id: &str) -> bool {
    let data = crate::data::GameData::embedded();
    let Some(def) = data.events.iter().find(|e| e.id == id) else {
        return false;
    };
    let mut rng = Rng::stream(s.seed, "narrative-forced", &[abs_week(s.date) as u64]);
    let Some(b) = bind_characters(s, def, &mut rng, &BTreeMap::new()) else {
        return false;
    };
    activate(s, def, b, abs_week(s.date), &mut rng);
    true
}

fn params_for(
    s: &GameState,
    def: &EventDef,
    b: &BTreeMap<String, PlayerId>,
) -> BTreeMap<String, String> {
    let mut m = BTreeMap::new();
    for (k, id) in b {
        if let Some(p) = s.players.get(id) {
            m.insert(k.clone(), p.full_name());
            m.insert(format!("{k}_first"), p.first_name.clone());
        }
    }
    let me = s.protagonist();
    m.insert("me".into(), me.first_name.clone());
    m.insert("club".into(), s.club_ref().name.clone());
    m.insert("coach".into(), s.club_ref().coach.name.clone());
    if def.tags.iter().any(|t| t == "agent") {
        for a in &crate::data::GameData::embedded().agents {
            m.insert(a.id.clone(), a.name.clone());
        }
    }
    m
}

pub fn view(s: &GameState) -> Option<EventView> {
    let a = s.narrative.active.as_ref()?;
    let def = crate::data::GameData::embedded()
        .events
        .iter()
        .find(|e| e.id == a.id)?;
    let (title_key, text_key, choices) = def.shown(a.variant.as_deref());
    Some(EventView {
        id: def.id.clone(),
        category: def.category.clone(),
        title_key: title_key.to_string(),
        text_key: text_key.to_string(),
        params: params_for(s, def, &a.bindings),
        choices: choices
            .iter()
            .map(|c| EventChoiceView {
                id: c.id.clone(),
                text_key: c.text_key.clone(),
                available: c
                    .conditions
                    .iter()
                    .all(|k| condition_holds(s, k, &a.bindings)),
            })
            .collect(),
    })
}

pub fn resolve(s: &mut GameState, choice_id: &str) -> Result<(), String> {
    let a = s.narrative.active.clone().ok_or("no active event")?;
    let data = crate::data::GameData::embedded();
    let def = data
        .events
        .iter()
        .find(|e| e.id == a.id)
        .ok_or("unknown event")?;
    let choice = def
        .shown(a.variant.as_deref())
        .2
        .iter()
        .find(|c| c.id == choice_id)
        .ok_or_else(|| format!("unknown choice '{choice_id}'"))?;
    if !choice
        .conditions
        .iter()
        .all(|k| condition_holds(s, k, &a.bindings))
    {
        return Err("choice not available".into());
    }
    let mut summary = Vec::new();
    for eff in &choice.effects {
        apply_effect(s, def, eff, &a.bindings, &mut summary);
    }
    let now = abs_week(s.date);
    for f in &choice.follow_ups {
        s.narrative.scheduled.push(ScheduledEvent {
            event: f.event.clone(),
            due_abs_week: now + f.in_weeks.max(1) as u32,
            bindings: a.bindings.clone(),
        });
    }
    s.narrative.last_outcome = Some(EventOutcomeView {
        event_id: def.id.clone(),
        choice_id: choice.id.clone(),
        outcome_key: choice.outcome_key.clone(),
        params: params_for(s, def, &a.bindings),
        effects: summary,
    });
    s.narrative.active = None;
    Ok(())
}

fn apply_effect(
    s: &mut GameState,
    def: &EventDef,
    eff: &Effect,
    b: &BTreeMap<String, PlayerId>,
    summary: &mut Vec<String>,
) {
    let sign = |d: f32| if d >= 0.0 { "+" } else { "-" };
    match eff {
        Effect::Stat { stat, delta } => {
            apply_stat(s, *stat, *delta);
            summary.push(format!("stat.{}:{}", serde_key(stat), sign(*delta)));
        }
        Effect::Attr { attr, delta } => {
            s.protagonist_mut().attributes.add(*attr, *delta);
            summary.push(format!("attr.{}:{}", serde_key(attr), sign(*delta)));
        }
        Effect::Potential { delta } => {
            let p = s.protagonist_mut();
            p.potential = (p.potential + delta).clamp(30.0, 99.0);
        }
        Effect::Relationship {
            character,
            affinity,
            trust,
            memory,
        } => {
            if let Some(id) = b.get(character) {
                let r = s.career.relationships.entry(*id).or_default();
                r.affinity = (r.affinity + affinity).clamp(-100.0, 100.0);
                r.trust = (r.trust + trust).clamp(0.0, 100.0);
                if let Some(m) = memory {
                    r.memories.push(m.clone());
                }
                summary.push(format!("relationship:{}", sign(*affinity)));
            }
        }
        Effect::SetFlag { flag } => s.career.set_flag(&substitute(flag, b)),
        Effect::ClearFlag { flag } => s.career.clear_flag(&substitute(flag, b)),
        Effect::Journal { key, importance } => {
            let params = params_for(s, def, b);
            let age = s.protagonist().age;
            s.career.journal.push(JournalEntry {
                season: s.date.season,
                week: s.date.week,
                age,
                key: key.clone(),
                params,
                importance: *importance,
            });
        }
        Effect::TrainingBonus { multiplier } => {
            s.career.training_bonus = multiplier.clamp(0.0, 3.0);
            summary.push(format!("training_bonus:{}", sign(multiplier - 1.0)));
        }
        Effect::Rest { weeks } => {
            let p = s.protagonist_mut();
            p.state.injury_weeks = p.state.injury_weeks.max(*weeks);
            summary.push("rest".into());
        }
        Effect::AcademyTrial { bonus } => {
            let admitted = crate::career::academy_trial(s, *bonus);
            summary.push(if admitted {
                "academy:+".into()
            } else {
                "academy:-".into()
            });
        }
        Effect::HireAgent { agent } => {
            if crate::employment::hire_agent(s, agent) {
                summary.push("agent:+".into());
            }
        }
    }
}

fn serde_key<T: Serialize>(v: &T) -> String {
    serde_json::to_value(v)
        .ok()
        .and_then(|v| v.as_str().map(str::to_string))
        .unwrap_or_default()
}

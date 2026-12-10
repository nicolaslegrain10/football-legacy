//! Event-based, probabilistic match engine.
//!
//! A match is a sequence of possessions. Each possession may produce passes,
//! duels, fouls, set pieces and shots; every statistic is derived from those
//! events. When the main character is directly involved in a significant
//! action, the engine pauses and exposes an `Intervention`.

use crate::cadence::QtePlan;
use crate::data::{Balancing, GameData};
use crate::intervention::{self, PendingIntervention};
use crate::rng::Rng;
use fl_domain::career::{Involvement, Settings};
use fl_domain::contracts::LineupView;
use fl_domain::matchday::*;
use fl_domain::player::{Player, Position};
use fl_domain::world::{Club, Fixture, Formation, Philosophy};
use fl_domain::{Attr, ClubId, PlayerId};

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Choices without QTE are bounded by `max_per_match` times this factor.
const REFUSAL_GUARD_FACTOR: u16 = 3;

pub type Players = BTreeMap<PlayerId, Player>;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OnPitch {
    pub id: PlayerId,
    pub slot: Position,
    pub fatigue: f32,
    pub entered: u8,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TeamSide {
    pub club: ClubId,
    pub formation: Formation,
    pub philosophy: Philosophy,
    pub coach_quality: f32,
    pub youth_trust: f32,
    pub on_pitch: Vec<OnPitch>,
    pub bench: Vec<PlayerId>,
    pub subs_made: u8,
    pub stats: TeamStats,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MatchSession {
    pub fixture: Fixture,
    pub rng: Rng,
    pub total_minutes: u8,
    pub total_phases: u32,
    pub phase: u32,
    pub goals: [u8; 2],
    pub sides: [TeamSide; 2],
    pub lines: BTreeMap<PlayerId, PlayerLine>,
    pub events: Vec<MatchEvent>,
    pub protagonist: Option<PlayerId>,
    pub protagonist_side: Option<Side>,
    pub pending: Option<PendingIntervention>,
    /// Every opportunity opened, with or without QTE (guard against loops).
    pub interventions_count: u8,
    pub next_intervention_id: u32,
    pub results: Vec<InterventionResult>,
    pub last_result: Option<InterventionResult>,
    pub finished: bool,
    pub half_time_done: bool,
    pub settings: Settings,
    pub lineup: LineupView,
    pub sub_windows_done: u8,
    /// Seed of the QTE cadence stream, independent from the match stream.
    #[serde(default)]
    pub cadence_seed: u64,
    /// QTE schedule of the character, set when he steps onto the pitch.
    #[serde(default)]
    pub qte_plan: Option<QtePlan>,
    /// Interventions of the character that led to a QTE (played or automatic).
    #[serde(default)]
    pub qte_played: u8,
}

/// Coach team selection: best XI by slot, weighing ability, form, coach
/// confidence, fatigue and a little rotation noise. Not just "overall".
pub fn select_lineup(
    club: &Club,
    players: &Players,
    rng: &mut Rng,
) -> (Vec<(PlayerId, Position)>, Vec<PlayerId>) {
    let slots = club.coach.formation.slots();
    let mut used: Vec<PlayerId> = Vec::new();
    let mut xi = Vec::new();
    // Fill scarce slots first.
    let mut order: Vec<usize> = (0..slots.len()).collect();
    order.sort_by_key(|i| match slots[*i] {
        Position::Gk => 0,
        Position::St => 1,
        Position::Cb => 2,
        _ => 3,
    });
    let noise: BTreeMap<PlayerId, f32> = club
        .squad
        .iter()
        .map(|id| (*id, rng.normal() * 2.0))
        .collect();
    let mut chosen = vec![None; slots.len()];
    for i in order {
        let slot = slots[i];
        let best = club
            .squad
            .iter()
            .filter(|id| !used.contains(id))
            .filter_map(|id| players.get(id))
            .filter(|p| p.is_available())
            .map(|p| (p.id, selection_score(p, slot, club) + noise[&p.id]))
            .max_by(|a, b| a.1.total_cmp(&b.1).then(b.0.cmp(&a.0)));
        if let Some((id, _)) = best {
            used.push(id);
            chosen[i] = Some((id, slot));
        }
    }
    for c in chosen.into_iter().flatten() {
        xi.push(c);
    }
    let mut bench: Vec<PlayerId> = club
        .squad
        .iter()
        .copied()
        .filter(|id| {
            !used.contains(id) && players.get(id).map(|p| p.is_available()).unwrap_or(false)
        })
        .collect();
    bench.sort_by(|a, b| {
        players[b]
            .overall()
            .total_cmp(&players[a].overall())
            .then(a.cmp(b))
    });
    bench.truncate(7);
    (xi, bench)
}

pub fn selection_score(p: &Player, slot: Position, club: &Club) -> f32 {
    let fit = if p.position == slot {
        1.0
    } else if p.secondary_position == Some(slot) {
        0.93
    } else if p.position.is_attacker() == slot.is_attacker()
        && slot != Position::Gk
        && p.position != Position::Gk
    {
        0.84
    } else {
        0.55
    };
    let s = &p.state;
    let trust = club.coach.youth_trust / 100.0;
    // Each philosophy weighs recent form vs. the coach's own judgement differently.
    let (form_w, trust_w) = match club.coach.philosophy {
        Philosophy::ResultsFirst => (0.24, 0.10),
        Philosophy::YouthDevelopment => (0.12, 0.22),
        _ => (0.17, 0.15),
    };
    p.ability_at(slot) * fit
        + (s.form - 50.0) * form_w
        + (s.coach_confidence - 50.0) * trust_w * (0.6 + 0.8 * trust)
        - (s.fatigue - 45.0).max(0.0) * 0.12
        + p.attributes.get(Attr::Professionalism) * 0.02
}

fn side_from(
    club: &Club,
    xi: Vec<(PlayerId, Position)>,
    bench: Vec<PlayerId>,
    players: &Players,
) -> TeamSide {
    TeamSide {
        club: club.id,
        formation: club.coach.formation,
        philosophy: club.coach.philosophy,
        coach_quality: club.coach.quality,
        youth_trust: club.coach.youth_trust,
        on_pitch: xi
            .into_iter()
            .map(|(id, slot)| OnPitch {
                id,
                slot,
                fatigue: players[&id].state.fatigue * 0.5,
                entered: 0,
            })
            .collect(),
        bench,
        subs_made: 0,
        stats: TeamStats::default(),
    }
}

impl MatchSession {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        seed: u64,
        fixture: &Fixture,
        home: &Club,
        away: &Club,
        players: &Players,
        protagonist: Option<PlayerId>,
        settings: &Settings,
        half_length: u8,
    ) -> Self {
        let mut rng = Rng::stream(seed, "match", &[fixture.id as u64]);
        let (hxi, hb) = select_lineup(home, players, &mut rng);
        let (axi, ab) = select_lineup(away, players, &mut rng);
        let protagonist_side = protagonist.and_then(|p| {
            if home.squad.contains(&p) {
                Some(Side::Home)
            } else if away.squad.contains(&p) {
                Some(Side::Away)
            } else {
                None
            }
        });
        let starts = protagonist
            .map(|p| hxi.iter().chain(axi.iter()).any(|(id, _)| *id == p))
            .unwrap_or(false);
        let lineup = LineupView {
            home: hxi.iter().map(|x| x.0).collect(),
            away: axi.iter().map(|x| x.0).collect(),
            home_bench: hb.clone(),
            away_bench: ab.clone(),
            protagonist_starts: starts,
            coach_reason_key: String::new(),
        };
        let mut lines = BTreeMap::new();
        for (side, xi) in [(Side::Home, &hxi), (Side::Away, &axi)] {
            for (id, slot) in xi.iter() {
                lines.insert(
                    *id,
                    PlayerLine {
                        player: *id,
                        side: Some(side),
                        position: Some(*slot),
                        started: true,
                        ..Default::default()
                    },
                );
            }
        }
        let total_minutes = half_length * 2;
        let bal = &GameData::embedded().balancing.match_;
        let total_phases = (total_minutes as f32 * bal.possessions_per_minute).round() as u32;
        let mut s = Self {
            fixture: fixture.clone(),
            rng,
            total_minutes,
            total_phases,
            phase: 0,
            goals: [0, 0],
            sides: [
                side_from(home, hxi, hb, players),
                side_from(away, axi, ab, players),
            ],
            lines,
            events: vec![],
            protagonist,
            protagonist_side,
            pending: None,
            interventions_count: 0,
            next_intervention_id: 1,
            results: vec![],
            last_result: None,
            finished: false,
            half_time_done: false,
            settings: settings.clone(),
            lineup,
            sub_windows_done: 0,
            cadence_seed: seed,
            qte_plan: None,
            qte_played: 0,
        };
        s.push_event(
            0,
            Side::Home,
            MatchEventKind::KickOff,
            None,
            None,
            None,
            false,
        );
        s
    }

    pub fn minute(&self) -> u8 {
        ((self.phase as f32 / self.total_phases as f32) * self.total_minutes as f32).floor() as u8
            + 1
    }

    #[allow(clippy::too_many_arguments)]
    pub fn push_event(
        &mut self,
        minute: u8,
        side: Side,
        kind: MatchEventKind,
        player: Option<PlayerId>,
        secondary: Option<PlayerId>,
        xg: Option<f32>,
        by_protagonist: bool,
    ) {
        self.events.push(MatchEvent {
            minute: minute.min(self.total_minutes),
            side,
            kind,
            player,
            secondary,
            xg,
            by_protagonist,
        });
    }

    pub fn line(&mut self, id: PlayerId) -> &mut PlayerLine {
        self.lines.entry(id).or_insert_with(|| PlayerLine {
            player: id,
            ..Default::default()
        })
    }

    pub fn protagonist_on_pitch(&self) -> bool {
        match (self.protagonist, self.protagonist_side) {
            (Some(p), Some(side)) => self.sides[side.idx()].on_pitch.iter().any(|o| o.id == p),
            _ => false,
        }
    }

    pub fn on_pitch_fatigue(&self, id: PlayerId) -> f32 {
        self.sides
            .iter()
            .flat_map(|s| s.on_pitch.iter())
            .find(|o| o.id == id)
            .map(|o| o.fatigue)
            .unwrap_or(0.0)
    }

    // ------------------------------------------------------------------
    // Strength model
    // ------------------------------------------------------------------

    fn effective(&self, p: &Player, op: &OnPitch) -> f32 {
        let s = &p.state;
        let m = 1.0 + (s.form - 50.0) / 600.0 + (s.morale - 50.0) / 800.0 - op.fatigue / 350.0;
        p.ability_at(op.slot) / 100.0 * m
    }

    pub fn unit(&self, side: Side, players: &Players, unit: Unit) -> f32 {
        let t = &self.sides[side.idx()];
        let mut sum = 0.0;
        let mut w = 0.0;
        for op in &t.on_pitch {
            let weight = unit.weight(op.slot);
            if weight > 0.0 {
                sum += self.effective(&players[&op.id], op) * weight;
                w += weight;
            }
        }
        let numbers = t.on_pitch.len() as f32 / 11.0;
        let base = if w > 0.0 { sum / w } else { 0.2 };
        let coach = 1.0 + (t.coach_quality - 55.0) / 1000.0;
        (base * numbers.powf(1.5) * coach).max(0.05)
    }

    pub(crate) fn pick_player(
        &mut self,
        side: Side,
        weights: fn(Position) -> f32,
        exclude: Option<PlayerId>,
    ) -> Option<PlayerId> {
        let t = &self.sides[side.idx()];
        let cands: Vec<(PlayerId, f32)> = t
            .on_pitch
            .iter()
            .filter(|o| Some(o.id) != exclude)
            .map(|o| (o.id, weights(o.slot)))
            .collect();
        let ws: Vec<f32> = cands.iter().map(|c| c.1).collect();
        self.rng.weighted_index(&ws).map(|i| cands[i].0)
    }

    pub(crate) fn keeper_of(&self, side: Side) -> Option<PlayerId> {
        self.keeper(side)
    }

    fn keeper(&self, side: Side) -> Option<PlayerId> {
        self.sides[side.idx()]
            .on_pitch
            .iter()
            .find(|o| o.slot == Position::Gk)
            .map(|o| o.id)
    }

    // ------------------------------------------------------------------
    // Main loop
    // ------------------------------------------------------------------

    /// Simulate until an intervention is required or the match ends.
    pub fn run(&mut self, players: &Players) {
        let data = GameData::embedded();
        while self.pending.is_none() && !self.finished {
            if self.phase >= self.total_phases {
                self.finish(players);
                break;
            }
            self.maybe_half_time();
            self.maybe_substitutions(players, &data.balancing);
            self.ensure_qte_plan(&data.balancing);
            self.simulate_possession(players, &data.balancing);
            self.tick_fatigue(players);
            self.phase += 1;
        }
    }

    fn maybe_half_time(&mut self) {
        if !self.half_time_done && self.phase >= self.total_phases / 2 {
            self.half_time_done = true;
            let m = self.total_minutes / 2;
            self.push_event(
                m,
                Side::Home,
                MatchEventKind::HalfTime,
                None,
                None,
                None,
                false,
            );
            for t in self.sides.iter_mut() {
                for o in t.on_pitch.iter_mut() {
                    o.fatigue = (o.fatigue - 6.0).max(0.0);
                }
            }
        }
    }

    fn tick_fatigue(&mut self, players: &Players) {
        let per_phase = 1.0 / GameData::embedded().balancing.match_.possessions_per_minute;
        for t in self.sides.iter_mut() {
            for o in t.on_pitch.iter_mut() {
                let stamina = players[&o.id].attributes.get(Attr::Stamina);
                let rate = if o.slot == Position::Gk {
                    0.25
                } else {
                    1.15 - stamina / 110.0
                };
                o.fatigue = (o.fatigue + rate * per_phase).min(100.0);
            }
        }
    }

    fn maybe_substitutions(&mut self, players: &Players, bal: &Balancing) {
        let windows = [bal.match_.substitution_minute_ratio, 0.78];
        let idx = self.sub_windows_done as usize;
        if idx >= windows.len() || (self.phase as f32) < self.total_phases as f32 * windows[idx] {
            return;
        }
        self.sub_windows_done += 1;
        let minute = self.minute();
        for side in [Side::Home, Side::Away] {
            let diff = self.goals[side.idx()] as i32 - self.goals[side.other().idx()] as i32;
            if idx == 0 {
                self.maybe_rotate_keeper(side, minute, players);
            }
            let n_subs = if idx == 0 { 2 } else { 1 };
            for _ in 0..n_subs {
                self.make_substitution(side, players, minute, diff);
            }
        }
    }

    /// Youth coaches often share the goal between keepers: the character on the
    /// bench may replace the starting keeper, depending on the coach's trust in youth.
    fn maybe_rotate_keeper(&mut self, side: Side, minute: u8, players: &Players) {
        let Some(me) = self.protagonist else { return };
        if players.get(&me).map(|p| p.position) != Some(Position::Gk) {
            return;
        }
        let t = &self.sides[side.idx()];
        let Some(bi) = t.bench.iter().position(|id| *id == me) else {
            return;
        };
        let Some(gi) = t.on_pitch.iter().position(|o| o.slot == Position::Gk) else {
            return;
        };
        if t.subs_made >= 5 || !self.rng.chance(t.youth_trust / 100.0 * 0.7) {
            return;
        }
        let t = &mut self.sides[side.idx()];
        if t.on_pitch[gi].id == me {
            return;
        }
        let out = t.on_pitch.remove(gi);
        t.bench.remove(bi);
        t.on_pitch.push(OnPitch {
            id: me,
            slot: Position::Gk,
            fatigue: 0.0,
            entered: minute,
        });
        t.subs_made += 1;
        let out_minutes = minute.saturating_sub(out.entered);
        self.line(out.id).minutes = out_minutes;
        let l = self.line(me);
        l.side = Some(side);
        l.position = Some(Position::Gk);
        l.started = false;
        self.push_event(
            minute,
            side,
            MatchEventKind::Substitution,
            Some(me),
            Some(out.id),
            None,
            true,
        );
    }

    fn make_substitution(&mut self, side: Side, players: &Players, minute: u8, diff: i32) {
        let t = &self.sides[side.idx()];
        if t.subs_made >= 5 || t.bench.is_empty() {
            return;
        }
        // Outfield player with highest fatigue (adjusted by performance) leaves.
        let mut worst: Option<(usize, f32)> = None;
        for (i, o) in t.on_pitch.iter().enumerate() {
            if o.slot == Position::Gk || o.entered > 0 {
                continue;
            }
            let rating_bias = self.lines.get(&o.id).map(live_rating_hint).unwrap_or(6.0);
            let score = o.fatigue - (rating_bias - 6.0) * 12.0;
            if worst.map(|w| score > w.1).unwrap_or(true) {
                worst = Some((i, score));
            }
        }
        let Some((out_idx, score)) = worst else {
            return;
        };
        if score < 30.0 {
            return;
        }
        let slot = t.on_pitch[out_idx].slot;
        // Candidate on the bench: best at that slot; chasing teams favour attackers.
        let protagonist = self.protagonist;
        let trust = t.youth_trust / 100.0;
        let mut best: Option<(usize, f32)> = None;
        for (bi, id) in t.bench.iter().enumerate() {
            let p = &players[id];
            let mut v = p.ability_at(slot) + (p.state.form - 50.0) * 0.1 + self.rng.normal() * 3.0;
            if diff < 0 && p.position.is_attacker() {
                v += 4.0;
            }
            if Some(*id) == protagonist {
                // Coaches who trust youth give the character a chance.
                v += (p.state.coach_confidence - 45.0) * 0.15 + trust * 4.0;
            }
            if best.map(|b| v > b.1).unwrap_or(true) {
                best = Some((bi, v));
            }
        }
        let Some((bi, _)) = best else { return };
        let t = &mut self.sides[side.idx()];
        let in_id = t.bench.remove(bi);
        let out = t.on_pitch.remove(out_idx);
        t.on_pitch.push(OnPitch {
            id: in_id,
            slot,
            fatigue: players[&in_id].state.fatigue * 0.4,
            entered: minute,
        });
        t.subs_made += 1;
        let out_minutes = minute.saturating_sub(out.entered);
        self.line(out.id).minutes = out_minutes;
        let l = self.line(in_id);
        l.side = Some(side);
        l.position = Some(slot);
        l.started = false;
        let by_me = Some(in_id) == self.protagonist || Some(out.id) == self.protagonist;
        self.push_event(
            minute,
            side,
            MatchEventKind::Substitution,
            Some(in_id),
            Some(out.id),
            None,
            by_me,
        );
    }

    fn simulate_possession(&mut self, players: &Players, bal: &Balancing) {
        let mb = &bal.match_;
        let minute = self.minute();
        let e = mb.strength_exponent;
        let hm = self.unit(Side::Home, players, Unit::Midfield) * (1.0 + mb.home_advantage);
        let am = self.unit(Side::Away, players, Unit::Midfield);
        let style = |s: &TeamSide| {
            if s.philosophy == Philosophy::Possession {
                1.08
            } else {
                1.0
            }
        };
        let ph = hm.powf(e) * style(&self.sides[0])
            / (hm.powf(e) * style(&self.sides[0]) + am.powf(e) * style(&self.sides[1]));
        let att = if self.rng.chance(ph) {
            Side::Home
        } else {
            Side::Away
        };
        let def = att.other();
        self.sides[att.idx()].stats.possessions += 1;

        // A planned QTE moment is due: the character gets the ball or faces the move.
        if self.try_planned_intervention(att, players, bal) {
            return;
        }

        // Defensive intervention: character pressing the opposition build-up.
        if self.try_defensive_intervention(att, players, bal) {
            return;
        }

        // Build-up: passes.
        let pass_a = self.unit(att, players, Unit::Passing);
        let press_d = self.unit(def, players, Unit::Defense);
        let p_pass = (0.80 + (pass_a - press_d) * 0.55).clamp(0.6, 0.93);
        let mut n_passes = self.rng.range_u32(2, 7);
        if self.sides[att.idx()].philosophy == Philosophy::Possession {
            n_passes += 2;
        }
        if self.sides[att.idx()].philosophy == Philosophy::Direct {
            n_passes = n_passes.saturating_sub(2).max(1);
        }
        let mut last_passer = None;
        for _ in 0..n_passes {
            let Some(passer) = self.pick_player(att, w_passer, None) else {
                return;
            };
            self.sides[att.idx()].stats.passes += 1;
            self.line(passer).passes += 1;
            if self.rng.chance(p_pass) {
                self.sides[att.idx()].stats.passes_completed += 1;
                self.line(passer).passes_completed += 1;
                last_passer = Some(passer);
            } else if self.rng.chance(0.55) {
                if let Some(int) = self.pick_player(def, w_defender, None) {
                    self.sides[def.idx()].stats.interceptions += 1;
                    self.line(int).interceptions += 1;
                }
                return;
            }
            // Otherwise the loose ball is recovered and the move goes on.
        }

        // Duel in midfield.
        if self.rng.chance(0.4) {
            let a = self.pick_player(att, w_passer, None);
            let d = self.pick_player(def, w_defender, None);
            if let (Some(a), Some(d)) = (a, d) {
                let pa = players[&a].attributes.weighted(&[
                    (Attr::Dribbling, 1.0),
                    (Attr::Strength, 0.8),
                    (Attr::Balance, 0.6),
                    (Attr::BallControl, 0.6),
                ]);
                let pd = players[&d].attributes.weighted(&[
                    (Attr::Tackling, 1.0),
                    (Attr::Strength, 0.8),
                    (Attr::Positioning, 0.6),
                    (Attr::Anticipation, 0.6),
                ]);
                let won = self.rng.chance(0.5 + (pa - pd) * 1.2);
                for (side, id, w) in [(att, a, won), (def, d, !won)] {
                    self.sides[side.idx()].stats.duels += 1;
                    let l = self.line(id);
                    l.duels += 1;
                    if w {
                        l.duels_won += 1;
                    }
                    if w {
                        self.sides[side.idx()].stats.duels_won += 1;
                    }
                }
                if !won {
                    self.line(d).tackles += 1;
                    // Foul?
                    if self.rng.chance(mb.foul_per_possession * 2.5) {
                        self.foul(def, d, a, minute, false);
                    }
                    return;
                }
            }
        }

        // Progression into the final third.
        let a_att = self.unit(att, players, Unit::Attack)
            * if att == Side::Home {
                1.0 + mb.home_advantage
            } else {
                1.0
            };
        let d_def = self.unit(def, players, Unit::Defense);
        let ratio = 2.0 * a_att.powf(e) / (a_att.powf(e) + d_def.powf(e));
        if !self
            .rng
            .chance((mb.build_up_base * mb.final_third_base * ratio).min(0.9))
        {
            if self.rng.chance(mb.foul_per_possession) {
                if let (Some(f), Some(v)) = (
                    self.pick_player(def, w_defender, None),
                    self.pick_player(att, w_passer, None),
                ) {
                    self.foul(def, f, v, minute, false);
                }
            }
            return;
        }

        // Character involvement?
        if self.try_attacking_intervention(att, players, bal, last_passer) {
            return;
        }
        if self.try_defending_intervention(att, players, bal) {
            return;
        }

        let r = self.rng.f32();
        let mut acc = mb.shot_given_final_third;
        if r < acc {
            self.npc_shot(att, players, bal, last_passer, ShotOrigin::OpenPlay);
            return;
        }
        acc += mb.corner_given_final_third;
        if r < acc {
            self.corner(att, players, bal);
            return;
        }
        acc += mb.offside_given_final_third;
        if r < acc {
            let p = self.pick_player(att, w_shooter, None);
            self.sides[att.idx()].stats.offsides += 1;
            self.push_event(minute, att, MatchEventKind::Offside, p, None, None, false);
            return;
        }
        acc += mb.foul_given_final_third;
        if r < acc {
            if let (Some(f), Some(v)) = (
                self.pick_player(def, w_defender, None),
                self.pick_player(att, w_shooter, None),
            ) {
                self.foul(def, f, v, minute, true);
                // Direct free kick attempt sometimes.
                if self.rng.chance(0.35) {
                    self.npc_shot(att, players, bal, None, ShotOrigin::FreeKick);
                }
            }
            return;
        }
        acc += mb.penalty_given_final_third;
        if r < acc {
            self.penalty(att, players, bal);
        }
        // Otherwise: attack fizzles out.
    }

    pub(crate) fn foul(
        &mut self,
        side: Side,
        fouler: PlayerId,
        victim: PlayerId,
        minute: u8,
        dangerous: bool,
    ) {
        let mb = &GameData::embedded().balancing.match_;
        self.sides[side.idx()].stats.fouls += 1;
        self.line(fouler).fouls += 1;
        self.push_event(
            minute,
            side,
            MatchEventKind::Foul,
            Some(fouler),
            Some(victim),
            None,
            false,
        );
        let yellow_p = mb.yellow_per_foul * if dangerous { 1.8 } else { 1.0 };
        if self.rng.chance(mb.red_per_foul) {
            self.send_off(side, fouler, minute);
        } else if self.rng.chance(yellow_p) {
            let already = self.lines.get(&fouler).map(|l| l.yellow_cards).unwrap_or(0);
            self.sides[side.idx()].stats.yellow_cards += 1;
            self.line(fouler).yellow_cards += 1;
            let by_me = Some(fouler) == self.protagonist;
            self.push_event(
                minute,
                side,
                MatchEventKind::YellowCard,
                Some(fouler),
                None,
                None,
                by_me,
            );
            if already >= 1 {
                self.send_off(side, fouler, minute);
            }
        }
    }

    fn send_off(&mut self, side: Side, id: PlayerId, minute: u8) {
        self.sides[side.idx()].stats.red_cards += 1;
        let entered = self.sides[side.idx()]
            .on_pitch
            .iter()
            .find(|o| o.id == id)
            .map(|o| o.entered)
            .unwrap_or(0);
        let l = self.line(id);
        l.red_cards += 1;
        l.minutes = minute.saturating_sub(entered);
        self.sides[side.idx()].on_pitch.retain(|o| o.id != id);
        let by_me = Some(id) == self.protagonist;
        self.push_event(
            minute,
            side,
            MatchEventKind::RedCard,
            Some(id),
            None,
            None,
            by_me,
        );
    }

    fn corner(&mut self, att: Side, players: &Players, bal: &Balancing) {
        let minute = self.minute();
        self.sides[att.idx()].stats.corners += 1;
        self.push_event(minute, att, MatchEventKind::Corner, None, None, None, false);
        if self.rng.chance(bal.match_.corner_to_shot) {
            self.npc_shot(att, players, bal, None, ShotOrigin::Header);
        }
    }

    fn penalty(&mut self, att: Side, players: &Players, bal: &Balancing) {
        let minute = self.minute();
        self.push_event(
            minute,
            att,
            MatchEventKind::PenaltyAwarded,
            None,
            None,
            None,
            false,
        );
        let mut taker = self.penalty_taker(att, players);
        if Some(taker) == self.protagonist && self.protagonist_side == Some(att) {
            if self.can_chain_intervention() {
                self.open_intervention(SituationKind::Penalty, att, players, None, bal);
                return;
            }
            // No QTE credit left: a teammate takes it, never the character
            // without a QTE.
            taker = self.penalty_taker_excluding(att, players, self.protagonist);
        }
        // The character in goal faces the penalty.
        let def = att.other();
        if self.protagonist_side == Some(def)
            && self.keeper(def).is_some()
            && self.keeper(def) == self.protagonist
            && self.can_chain_intervention()
        {
            self.open_intervention(SituationKind::PenaltyAgainst, def, players, None, bal);
            return;
        }
        self.npc_shot_from(att, players, bal, taker, None, ShotOrigin::Penalty);
    }

    /// Penalty awarded to `att` from an intervention (foul in the box).
    pub(crate) fn award_penalty(&mut self, att: Side, players: &Players) {
        let bal = &GameData::embedded().balancing;
        self.penalty(att, players, bal);
    }

    pub fn penalty_taker(&self, side: Side, players: &Players) -> PlayerId {
        self.penalty_taker_excluding(side, players, None)
    }

    /// Best penalty taker of `side`, leaving out `exclude` (the character
    /// when he has no QTE credit left).
    pub fn penalty_taker_excluding(
        &self,
        side: Side,
        players: &Players,
        exclude: Option<PlayerId>,
    ) -> PlayerId {
        self.sides[side.idx()]
            .on_pitch
            .iter()
            .filter(|o| o.slot != Position::Gk && Some(o.id) != exclude)
            .max_by(|a, b| {
                let sa = players[&a.id].attributes.get(Attr::Penalties)
                    + players[&a.id].attributes.get(Attr::Composure) * 0.3;
                let sb = players[&b.id].attributes.get(Attr::Penalties)
                    + players[&b.id].attributes.get(Attr::Composure) * 0.3;
                sa.total_cmp(&sb).then(b.id.cmp(&a.id))
            })
            .map(|o| o.id)
            .unwrap_or_else(|| self.sides[side.idx()].on_pitch[0].id)
    }

    fn npc_shot(
        &mut self,
        att: Side,
        players: &Players,
        bal: &Balancing,
        passer: Option<PlayerId>,
        origin: ShotOrigin,
    ) {
        let weights = if origin == ShotOrigin::Header {
            w_header
        } else {
            w_shooter
        };
        let Some(mut shooter) = self.pick_player(att, weights, None) else {
            return;
        };
        if Some(shooter) == self.protagonist {
            // A real shot may advance the next window, like a penalty won.
            // If all credit is used, a teammate takes the same opportunity.
            if self.can_chain_intervention() {
                // Keep the chance that the possession actually produced.
                // A close-range opportunity should not become a generic
                // long shot just because the character takes the QTE.
                let xg = self.sample_shot_xg(origin, bal);
                let situation = match origin {
                    ShotOrigin::Header => SituationKind::CrossIncoming,
                    ShotOrigin::OpenPlay if xg >= 0.32 => SituationKind::InBoxChance,
                    _ => SituationKind::EdgeOfBox,
                };
                self.open_intervention_with_shot(situation, att, players, passer, bal, Some(xg));
                return;
            }
            let Some(teammate) = self.pick_player(att, weights, self.protagonist) else {
                return;
            };
            shooter = teammate;
        }
        self.npc_shot_from(att, players, bal, shooter, passer, origin);
    }

    fn sample_shot_xg(&mut self, origin: ShotOrigin, bal: &Balancing) -> f32 {
        let mb = &bal.match_;
        match origin {
            ShotOrigin::Penalty => 0.76,
            ShotOrigin::FreeKick => self.rng.range_f32(0.04, 0.09),
            ShotOrigin::Header => self.rng.range_f32(0.05, 0.16),
            ShotOrigin::OpenPlay => {
                let r = self.rng.f32();
                if r < mb.big_chance_share {
                    self.rng.range_f32(0.32, 0.58)
                } else if r < mb.big_chance_share + mb.good_chance_share {
                    self.rng.range_f32(0.11, 0.24)
                } else {
                    self.rng.range_f32(0.02, 0.08)
                }
            }
        }
    }

    pub fn npc_shot_from(
        &mut self,
        att: Side,
        players: &Players,
        bal: &Balancing,
        shooter: PlayerId,
        passer: Option<PlayerId>,
        origin: ShotOrigin,
    ) -> bool {
        let mb = &bal.match_;
        let def = att.other();
        let xg = self.sample_shot_xg(origin, bal);
        let sp = &players[&shooter];
        let finishing = match origin {
            ShotOrigin::Header => sp
                .attributes
                .weighted(&[(Attr::Heading, 1.0), (Attr::Positioning, 0.5)]),
            ShotOrigin::Penalty => sp
                .attributes
                .weighted(&[(Attr::Penalties, 1.0), (Attr::Composure, 0.6)]),
            ShotOrigin::FreeKick => sp
                .attributes
                .weighted(&[(Attr::FreeKicks, 1.0), (Attr::Technique, 0.4)]),
            ShotOrigin::OpenPlay => sp.attributes.weighted(&[
                (Attr::Finishing, 1.0),
                (Attr::Composure, 0.5),
                (Attr::Technique, 0.3),
            ]),
        };
        let gk = self
            .keeper(def)
            .map(|k| {
                players[&k]
                    .attributes
                    .weighted(Position::Gk.key_attributes())
            })
            .unwrap_or(0.1);
        let p_goal = (xg
            * (1.0 + (finishing - 0.4) * mb.goal_finishing_weight * 2.0)
            * (1.0 - (gk - 0.4) * mb.goal_keeper_weight * 2.0))
            .clamp(0.005, 0.9);
        let assisted = passer.filter(|p| {
            *p != shooter && origin == ShotOrigin::OpenPlay && self.rng.chance(mb.assist_share)
        });
        self.record_shot(att, shooter, assisted, xg, p_goal, origin, false)
    }

    /// Shot counters shared by every attempt (shots, xG, key pass, big chance).
    fn count_shot(
        &mut self,
        att: Side,
        shooter: PlayerId,
        assisted: Option<PlayerId>,
        xg: f32,
        origin: ShotOrigin,
        by_me: bool,
    ) {
        let minute = self.minute();
        self.sides[att.idx()].stats.shots += 1;
        self.sides[att.idx()].stats.xg += xg;
        {
            let l = self.line(shooter);
            l.shots += 1;
            l.xg += xg;
        }
        if let Some(a) = assisted {
            self.sides[att.idx()].stats.chances_created += 1;
            let l = self.line(a);
            l.key_passes += 1;
            l.xa += xg;
        }
        if xg >= 0.3 && origin == ShotOrigin::OpenPlay {
            self.push_event(
                minute,
                att,
                MatchEventKind::BigChance,
                Some(shooter),
                assisted,
                Some(xg),
                by_me,
            );
        }
    }

    /// A shot the character's execution sent off target: always recorded as
    /// wide (or as a missed penalty without a save), never as a goal.
    pub fn record_off_target(
        &mut self,
        att: Side,
        shooter: PlayerId,
        assisted: Option<PlayerId>,
        xg: f32,
        origin: ShotOrigin,
        by_me: bool,
    ) {
        let minute = self.minute();
        self.count_shot(att, shooter, assisted, xg, origin, by_me);
        let kind = if origin == ShotOrigin::Penalty {
            MatchEventKind::PenaltyMissed
        } else {
            MatchEventKind::ShotWide
        };
        self.push_event(minute, att, kind, Some(shooter), assisted, Some(xg), by_me);
    }

    /// Shared resolution for every shot (NPC or character). Returns true on goal.
    #[allow(clippy::too_many_arguments)]
    pub fn record_shot(
        &mut self,
        att: Side,
        shooter: PlayerId,
        assisted: Option<PlayerId>,
        xg: f32,
        p_goal: f32,
        origin: ShotOrigin,
        by_me: bool,
    ) -> bool {
        self.record_shot_as(
            att,
            shooter,
            assisted,
            xg,
            p_goal,
            origin,
            by_me,
            ShotFate::Open,
        )
    }

    /// Like `record_shot`, with the fate of a shot that does not score fixed
    /// by what the player was shown (see `ShotFate`).
    #[allow(clippy::too_many_arguments)]
    pub fn record_shot_as(
        &mut self,
        att: Side,
        shooter: PlayerId,
        assisted: Option<PlayerId>,
        xg: f32,
        p_goal: f32,
        origin: ShotOrigin,
        by_me: bool,
        fate: ShotFate,
    ) -> bool {
        let mb = &GameData::embedded().balancing.match_;
        let minute = self.minute();
        let def = att.other();
        self.count_shot(att, shooter, assisted, xg, origin, by_me);
        if fate != ShotFate::Missed && self.rng.chance(p_goal) {
            self.goals[att.idx()] += 1;
            self.sides[att.idx()].stats.shots_on_target += 1;
            let l = self.line(shooter);
            l.shots_on_target += 1;
            l.goals += 1;
            if let Some(a) = assisted {
                self.line(a).assists += 1;
            }
            let kind = if origin == ShotOrigin::Penalty {
                MatchEventKind::PenaltyGoal
            } else {
                MatchEventKind::Goal
            };
            self.push_event(
                minute,
                att,
                kind,
                Some(shooter),
                assisted,
                Some(xg),
                by_me || assisted == self.protagonist && assisted.is_some(),
            );
            return true;
        }
        // Only a free shot can still be blocked or saved by chance.
        let r = if fate == ShotFate::Open {
            self.rng.f32()
        } else {
            1.0
        };
        if origin != ShotOrigin::Penalty && r < mb.block_share {
            self.push_event(
                minute,
                att,
                MatchEventKind::ShotBlocked,
                Some(shooter),
                None,
                Some(xg),
                by_me,
            );
            if let Some(b) = self.pick_player(def, w_defender, None) {
                self.line(b).tackles += 1;
            }
            if self.rng.chance(0.35) {
                self.sides[att.idx()].stats.corners += 1;
                self.push_event(minute, att, MatchEventKind::Corner, None, None, None, false);
            }
        } else if fate == ShotFate::OnTarget
            || (fate == ShotFate::Open && self.rng.chance(mb.save_share_of_on_target))
        {
            self.sides[att.idx()].stats.shots_on_target += 1;
            self.sides[def.idx()].stats.saves += 1;
            self.line(shooter).shots_on_target += 1;
            if let Some(k) = self.keeper(def) {
                self.line(k).saves += 1;
            }
            let kind = if origin == ShotOrigin::Penalty {
                MatchEventKind::PenaltyMissed
            } else {
                MatchEventKind::ShotSaved
            };
            self.push_event(
                minute,
                att,
                kind,
                Some(shooter),
                self.keeper(def),
                Some(xg),
                by_me,
            );
        } else {
            let kind = if origin == ShotOrigin::Penalty {
                MatchEventKind::PenaltyMissed
            } else {
                MatchEventKind::ShotWide
            };
            self.push_event(minute, att, kind, Some(shooter), None, Some(xg), by_me);
        }
        false
    }

    // ------------------------------------------------------------------
    // Interventions
    // ------------------------------------------------------------------

    /// The character may take part in an action right now (pitch, safety cap).
    fn can_take_part(&self) -> bool {
        let max = GameData::embedded().balancing.intervention.max_per_match;
        // The safety cap bears on the QTEs; choices without QTE only hit a
        // wider guard, so that refusals cannot use up the QTE quota.
        self.protagonist_on_pitch()
            && self.qte_played < max
            && u16::from(self.interventions_count)
                < (u16::from(max) * REFUSAL_GUARD_FACTOR).min(u16::from(u8::MAX))
            && self.pending.is_none()
    }

    /// A natural trigger may open an intervention: the QTE quota of the
    /// windows opened so far is not used up (see `crate::cadence`).
    pub fn can_intervene(&self) -> bool {
        self.can_take_part()
            && self
                .qte_plan
                .as_ref()
                .is_some_and(|p| p.allows(self.phase, self.qte_played))
    }

    /// A follow-up (penalty, box opened after a dribble) may become an
    /// intervention: it may use the next QTE window in advance.
    pub fn can_chain_intervention(&self) -> bool {
        self.can_take_part()
            && self
                .qte_plan
                .as_ref()
                .is_some_and(|p| p.has_credit(self.phase, self.qte_played))
    }

    /// Number of QTEs planned for the character in this match.
    /// Once the character has left the pitch (substitution, red card) the
    /// target is brought back to the QTEs actually reached.
    pub fn qte_target(&self) -> u8 {
        self.qte_plan
            .as_ref()
            .map(|p| {
                if self.protagonist_on_pitch() {
                    p.target
                } else {
                    p.target.min(self.qte_played)
                }
            })
            .unwrap_or(0)
    }

    /// Plans the character's QTEs when he steps onto the pitch.
    fn ensure_qte_plan(&mut self, bal: &Balancing) {
        if self.qte_plan.is_some() || !self.protagonist_on_pitch() {
            return;
        }
        self.qte_plan = Some(QtePlan::new(
            self.cadence_seed,
            self.fixture.id as u64,
            self.phase,
            self.total_phases,
            bal.match_.possessions_per_minute,
            bal.intervention.qte_per_90,
        ));
    }

    /// Records how an intervention ended for the cadence: a QTE counts toward
    /// the target, a choice without QTE reschedules an opportunity.
    pub(crate) fn note_intervention_outcome(&mut self, with_qte: bool) {
        if with_qte {
            self.qte_played = self.qte_played.saturating_add(1);
            if let Some(p) = self.qte_plan.as_mut() {
                p.declined = 0;
            }
        } else if let Some(p) = self.qte_plan.as_mut() {
            p.reschedule(self.phase);
        }
    }

    /// An opportunity was already declined since the last QTE: the automatic
    /// mode then picks an action with a QTE, as a player keen to take part.
    pub fn qte_overdue(&self) -> bool {
        self.qte_plan.as_ref().is_some_and(|p| p.declined > 0)
    }

    fn protagonist_slot(&self, side: Side) -> Position {
        let me = self.protagonist;
        self.sides[side.idx()]
            .on_pitch
            .iter()
            .find(|o| Some(o.id) == me)
            .map(|o| o.slot)
            .unwrap_or(Position::Cm)
    }

    /// The deadline of a QTE window has passed: create a coherent opportunity
    /// for the character's position, from the side that has the ball.
    fn try_planned_intervention(&mut self, att: Side, players: &Players, bal: &Balancing) -> bool {
        let Some(my_side) = self.protagonist_side else {
            return false;
        };
        let due = self
            .qte_plan
            .as_ref()
            .is_some_and(|p| p.due(self.phase, self.qte_played));
        if !due || !self.can_take_part() {
            return false;
        }
        let slot = self.protagonist_slot(my_side);
        let table = if att == my_side {
            planned_attacking_situations(slot)
        } else {
            planned_defending_situations(slot)
        };
        let goal_diff =
            i16::from(self.goals[my_side.idx()]) - i16::from(self.goals[my_side.other().idx()]);
        let late = self.total_phases.saturating_sub(self.phase) <= self.total_phases / 4;
        let ws: Vec<f32> = table
            .iter()
            .map(|&(kind, w)| w * planned_context_weight(kind, att == my_side, late, goal_diff))
            .collect();
        let i = self.rng.weighted_index(&ws).unwrap_or(0);
        self.open_intervention(table[i].0, my_side, players, None, bal);
        true
    }

    fn involvement_rate(&self) -> f32 {
        let ib = &GameData::embedded().balancing.intervention;
        match self.settings.involvement {
            Involvement::Low => ib.rate_low,
            Involvement::Normal => ib.rate_normal,
            Involvement::High => ib.rate_high,
        }
    }

    fn try_attacking_intervention(
        &mut self,
        att: Side,
        players: &Players,
        bal: &Balancing,
        passer: Option<PlayerId>,
    ) -> bool {
        if self.protagonist_side != Some(att) || !self.can_intervene() {
            return false;
        }
        let slot = self.protagonist_slot(att);
        let share =
            bal.intervention.attack_share_striker * w_shooter(slot) / w_shooter(Position::St);
        if !self.rng.chance(share * self.involvement_rate() * 0.75) {
            return false;
        }
        let situations = attacking_situations(slot);
        let ws: Vec<f32> = situations.iter().map(|s| s.1).collect();
        let i = self.rng.weighted_index(&ws).unwrap_or(0);
        self.open_intervention(situations[i].0, att, players, passer, bal);
        true
    }

    fn try_defensive_intervention(
        &mut self,
        att: Side,
        players: &Players,
        bal: &Balancing,
    ) -> bool {
        let Some(my_side) = self.protagonist_side else {
            return false;
        };
        if my_side == att || !self.can_intervene() {
            return false;
        }
        let slot = self.protagonist_slot(my_side);
        if !slot.is_attacker() {
            return false;
        }
        if !self
            .rng
            .chance(bal.intervention.defensive_trigger_rate * self.involvement_rate())
        {
            return false;
        }
        self.open_intervention(SituationKind::PressingTrigger, my_side, players, None, bal);
        true
    }

    /// The opponent reached the final third: a defender or the keeper may be involved.
    fn try_defending_intervention(
        &mut self,
        att: Side,
        players: &Players,
        bal: &Balancing,
    ) -> bool {
        let Some(my_side) = self.protagonist_side else {
            return false;
        };
        if my_side == att || !self.can_intervene() {
            return false;
        }
        let slot = self.protagonist_slot(my_side);
        let share = match slot {
            Position::Gk => 0.26,
            Position::Cb => 0.3,
            Position::Fb | Position::Dm => 0.22,
            Position::Cm => 0.1,
            _ => 0.0,
        };
        if share == 0.0 || !self.rng.chance(share * self.involvement_rate() * 0.75) {
            return false;
        }
        let table = defending_situations(slot);
        let ws: Vec<f32> = table.iter().map(|x| x.1).collect();
        let i = self.rng.weighted_index(&ws).unwrap_or(0);
        self.open_intervention(table[i].0, my_side, players, None, bal);
        true
    }

    pub fn open_intervention(
        &mut self,
        situation: SituationKind,
        my_side: Side,
        players: &Players,
        passer: Option<PlayerId>,
        bal: &Balancing,
    ) {
        self.open_intervention_with_shot(situation, my_side, players, passer, bal, None);
    }

    fn open_intervention_with_shot(
        &mut self,
        situation: SituationKind,
        my_side: Side,
        players: &Players,
        passer: Option<PlayerId>,
        bal: &Balancing,
        natural_shot_xg: Option<f32>,
    ) {
        let id = self.next_intervention_id;
        self.next_intervention_id += 1;
        self.interventions_count = self.interventions_count.saturating_add(1);
        let mut pending = intervention::build(self, id, situation, my_side, players, passer, bal);
        pending.natural_shot_xg = natural_shot_xg;
        if self.settings.auto_qte {
            // Accessibility: fully automatic — the character decides and executes.
            self.pending = Some(pending);
            intervention::auto_resolve(self, players);
        } else {
            self.pending = Some(pending);
        }
    }

    // ------------------------------------------------------------------
    // Full time
    // ------------------------------------------------------------------

    fn finish(&mut self, players: &Players) {
        let total = self.total_minutes;
        self.push_event(
            total,
            Side::Home,
            MatchEventKind::FullTime,
            None,
            None,
            None,
            false,
        );
        for side in [Side::Home, Side::Away] {
            let ops: Vec<OnPitch> = self.sides[side.idx()].on_pitch.clone();
            for o in ops {
                self.line(o.id).minutes = total.saturating_sub(o.entered).max(1);
            }
        }
        let goals = self.goals;
        let ids: Vec<PlayerId> = self.lines.keys().copied().collect();
        for id in ids {
            let l = self.lines[&id].clone();
            let Some(side) = l.side else { continue };
            let gf = goals[side.idx()] as i32;
            let ga = goals[side.other().idx()] as i32;
            let r = rating(&l, gf, ga, players.get(&id).map(|p| p.position));
            self.line(id).rating = r;
        }
        self.finished = true;
    }

    pub fn report(&self) -> MatchReport {
        let motm = self
            .lines
            .values()
            .filter(|l| l.minutes > 0)
            .max_by(|a, b| a.rating.total_cmp(&b.rating).then(b.player.cmp(&a.player)))
            .map(|l| l.player);
        MatchReport {
            fixture: self.fixture.id,
            week: self.fixture.week,
            home: self.fixture.home,
            away: self.fixture.away,
            home_goals: self.goals[0],
            away_goals: self.goals[1],
            events: self.events.clone(),
            home_stats: self.sides[0].stats.clone(),
            away_stats: self.sides[1].stats.clone(),
            lines: self
                .lines
                .values()
                .filter(|l| l.minutes > 0)
                .cloned()
                .collect(),
            man_of_the_match: motm,
            interventions: self.results.clone(),
        }
    }
}

/// Attacking situations of the character, by position, once his team reaches
/// the final third.
fn attacking_situations(slot: Position) -> &'static [(SituationKind, f32)] {
    use SituationKind::*;
    match slot {
        Position::St => &[
            (InBoxChance, 0.36),
            (EdgeOfBox, 0.26),
            (CrossIncoming, 0.18),
            (Counterattack, 0.2),
        ],
        Position::W | Position::Am => &[
            (EdgeOfBox, 0.36),
            (Counterattack, 0.34),
            (InBoxChance, 0.2),
            (CrossIncoming, 0.1),
        ],
        _ => &[
            (EdgeOfBox, 0.6),
            (Counterattack, 0.25),
            (CrossIncoming, 0.15),
        ],
    }
}

/// Situations of a defender or keeper when the opponent reaches the final third.
fn defending_situations(slot: Position) -> &'static [(SituationKind, f32)] {
    use SituationKind::*;
    match slot {
        Position::Gk => &[
            (KeeperShot, 0.55),
            (KeeperOneOnOne, 0.2),
            (KeeperCross, 0.25),
        ],
        Position::Cb => &[
            (AerialDuel, 0.3),
            (ShotToBlock, 0.25),
            (ThroughBallDefence, 0.25),
            (AttackerDribbling, 0.2),
        ],
        Position::Fb => &[
            (AttackerDribbling, 0.45),
            (ThroughBallDefence, 0.25),
            (AerialDuel, 0.15),
            (ShotToBlock, 0.15),
        ],
        _ => &[
            (ShotToBlock, 0.35),
            (AttackerDribbling, 0.35),
            (ThroughBallDefence, 0.3),
        ],
    }
}

/// Tilt eligible situations in the last quarter of a one-goal match;
/// the schedule and the set of situations for the position stay unchanged.
fn planned_context_weight(kind: SituationKind, has_ball: bool, late: bool, goal_diff: i16) -> f32 {
    use SituationKind::*;
    match (late, goal_diff, has_ball, kind) {
        (true, -1, true, InBoxChance | CrossIncoming)
        | (true, 1, false, AerialDuel | ShotToBlock | KeeperCross) => 1.5,
        _ => 1.0,
    }
}

/// Planned QTE moment while the character's team has the ball. Keepers
/// restart play, centre-backs mostly go up for set pieces: no position is
/// forced into a shot every time.
fn planned_attacking_situations(slot: Position) -> &'static [(SituationKind, f32)] {
    use SituationKind::*;
    match slot {
        Position::Gk => &[(KeeperDistribution, 1.0)],
        Position::Cb => &[(CrossIncoming, 0.6), (EdgeOfBox, 0.4)],
        Position::Fb => &[
            (Counterattack, 0.4),
            (EdgeOfBox, 0.35),
            (CrossIncoming, 0.25),
        ],
        // Planned moments start further from goal than natural ones (the
        // move has not reached the box yet): fewer clear-cut chances.
        Position::St => &[
            (EdgeOfBox, 0.35),
            (Counterattack, 0.25),
            (CrossIncoming, 0.25),
            (InBoxChance, 0.15),
        ],
        Position::W | Position::Am => &[
            (EdgeOfBox, 0.4),
            (Counterattack, 0.35),
            (CrossIncoming, 0.15),
            (InBoxChance, 0.1),
        ],
        other => attacking_situations(other),
    }
}

/// Planned QTE moment while the opponent has the ball: forwards press,
/// everybody else defends the move.
fn planned_defending_situations(slot: Position) -> &'static [(SituationKind, f32)] {
    if slot.is_attacker() {
        &[(SituationKind::PressingTrigger, 1.0)]
    } else {
        defending_situations(slot)
    }
}

/// What becomes of a shot that does not score.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShotFate {
    /// Left to chance: blocked, saved or wide (automatic play).
    Open,
    /// The shot was shown on target to the player: the keeper stops it.
    OnTarget,
    /// The shot beat the keeper but misses the frame.
    Missed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ShotOrigin {
    OpenPlay,
    Header,
    FreeKick,
    Penalty,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unit {
    Attack,
    Midfield,
    Defense,
    Passing,
}

impl Unit {
    fn weight(self, p: Position) -> f32 {
        use Position::*;
        match (self, p) {
            (Unit::Attack, St) => 1.0,
            (Unit::Attack, W) => 0.9,
            (Unit::Attack, Am) => 0.8,
            (Unit::Attack, Cm) => 0.3,
            (Unit::Midfield, Cm) | (Unit::Midfield, Dm) => 1.0,
            (Unit::Midfield, Am) => 0.8,
            (Unit::Midfield, W) => 0.4,
            (Unit::Defense, Cb) => 1.0,
            (Unit::Defense, Fb) => 0.8,
            (Unit::Defense, Dm) => 0.7,
            (Unit::Defense, Gk) => 0.5,
            (Unit::Passing, Cm) | (Unit::Passing, Am) => 1.0,
            (Unit::Passing, Dm) | (Unit::Passing, Cb) => 0.7,
            (Unit::Passing, Fb) | (Unit::Passing, W) => 0.5,
            _ => 0.0,
        }
    }
}

pub fn w_passer(p: Position) -> f32 {
    use Position::*;
    match p {
        Gk => 0.4,
        Cb => 1.0,
        Fb => 1.0,
        Dm => 1.4,
        Cm => 1.6,
        Am => 1.2,
        W => 0.9,
        St => 0.5,
    }
}
pub fn w_defender(p: Position) -> f32 {
    use Position::*;
    match p {
        Gk => 0.05,
        Cb => 1.4,
        Fb => 1.0,
        Dm => 1.4,
        Cm => 0.8,
        Am => 0.3,
        W => 0.3,
        St => 0.15,
    }
}
pub fn w_shooter(p: Position) -> f32 {
    use Position::*;
    match p {
        Gk => 0.0,
        Cb => 0.12,
        Fb => 0.12,
        Dm => 0.2,
        Cm => 0.4,
        Am => 0.7,
        W => 0.8,
        St => 1.2,
    }
}
pub fn w_header(p: Position) -> f32 {
    use Position::*;
    match p {
        Gk => 0.0,
        Cb => 0.9,
        Fb => 0.2,
        Dm => 0.4,
        Cm => 0.3,
        Am => 0.2,
        W => 0.3,
        St => 1.2,
    }
}

fn live_rating_hint(l: &PlayerLine) -> f32 {
    6.0 + l.goals as f32 + l.assists as f32 * 0.6 + l.key_passes as f32 * 0.15
        - (l.passes as f32 - l.passes_completed as f32) * 0.05
}

/// Match rating 3.0..10.0 derived only from recorded events.
pub fn rating(l: &PlayerLine, gf: i32, ga: i32, natural: Option<Position>) -> f32 {
    let pos = l.position.or(natural).unwrap_or(Position::Cm);
    let mut r = 6.0;
    r += l.goals as f32 * 1.0;
    r += l.assists as f32 * 0.7;
    r += l.shots_on_target as f32 * 0.12;
    r -= (l.shots.saturating_sub(l.shots_on_target)) as f32 * 0.04;
    r += l.key_passes as f32 * 0.15;
    r += l.xg * 0.3 + l.xa * 0.3;
    r += l.dribbles_won as f32 * 0.12;
    r -= (l.dribbles.saturating_sub(l.dribbles_won)) as f32 * 0.07;
    r += (l.passes_completed as f32 - 0.82 * l.passes as f32) * 0.04;
    r += l.tackles as f32 * 0.1 + l.interceptions as f32 * 0.08;
    r += l.duels_won as f32 * 0.04 - (l.duels.saturating_sub(l.duels_won)) as f32 * 0.03;
    r += l.saves as f32 * 0.28;
    r -= l.yellow_cards as f32 * 0.3 + l.red_cards as f32 * 1.5;
    r += match gf.cmp(&ga) {
        std::cmp::Ordering::Greater => 0.3,
        std::cmp::Ordering::Equal => 0.0,
        std::cmp::Ordering::Less => -0.3,
    };
    if matches!(pos, Position::Gk | Position::Cb | Position::Fb) {
        r -= ga as f32 * 0.18;
        if ga == 0 {
            r += 0.5;
        }
    }
    // Short cameos stay close to average.
    let w = (l.minutes as f32 / 30.0).min(1.0);
    let r = 6.0 + (r - 6.0) * (0.4 + 0.6 * w);
    (r.clamp(3.0, 10.0) * 10.0).round() / 10.0
}

#[cfg(test)]
mod planned_context_tests {
    use super::{intervention, GameData, MatchSession};
    use super::{planned_context_weight as weight, SituationKind::*};
    use crate::{autoplay::default_input, Engine};
    use fl_domain::contracts::Command;
    use fl_domain::matchday::{ActionKind, QteInput, Side};
    use fl_domain::player::Position;

    #[test]
    fn late_tight_scores_change_the_kind_not_the_number_of_moments() {
        assert!(weight(InBoxChance, true, true, -1) > weight(EdgeOfBox, true, true, -1));
        assert_eq!(weight(InBoxChance, true, true, 1), 1.0);
        assert!(weight(ShotToBlock, false, true, 1) > weight(ThroughBallDefence, false, true, 1));
        assert_eq!(weight(ShotToBlock, false, true, -1), 1.0);
        assert_eq!(weight(InBoxChance, true, false, -1), 1.0);
        assert_eq!(weight(KeeperCross, false, true, 2), 1.0);
        assert_eq!(weight(KeeperCross, false, true, 0), 1.0);
    }

    #[test]
    fn a_natural_chance_keeps_its_xg_when_played_and_older_pending_data_still_loads() {
        let mut e = Engine::new();
        e.apply(&Command::NewCareer {
            input: default_input(17, Position::St),
        })
        .unwrap();
        let state = e.state.unwrap();
        let me = state.career.player;
        let fixture = state
            .competition
            .fixtures
            .iter()
            .find(|f| f.home == state.club || f.away == state.club)
            .unwrap();
        let home = state.club_by_id(fixture.home);
        let away = state.club_by_id(fixture.away);
        let side = if fixture.home == state.club {
            Side::Home
        } else {
            Side::Away
        };
        let mut settings = state.career.settings.clone();
        settings.auto_qte = false;
        let mut m = MatchSession::new(
            1,
            fixture,
            home,
            away,
            &state.players,
            Some(me),
            &settings,
            45,
        );
        m.open_intervention_with_shot(
            InBoxChance,
            side,
            &state.players,
            None,
            &GameData::embedded().balancing,
            Some(0.37),
        );
        let mut old = serde_json::to_value(m.pending.as_ref().unwrap()).unwrap();
        old.as_object_mut().unwrap().remove("natural_shot_xg");
        let restored: intervention::PendingIntervention = serde_json::from_value(old).unwrap();
        assert_eq!(restored.natural_shot_xg, None);
        assert!(intervention::choose(&mut m, ActionKind::FirstTimeShot, &state.players).unwrap());
        let shot_input = QteInput::Contact {
            error_ms: 0,
            aim_x: 0.5,
        };
        intervention::submit(&mut m, &shot_input, &state.players).unwrap();
        assert!(m
            .events
            .iter()
            .any(|e| e.player == Some(me) && e.by_protagonist && e.xg == Some(0.37)));
    }

    /// Counts the planned moments opened for a striker with the ball in the
    /// last quarter, for a given score from his side's point of view.
    fn planned_chances(goal_diff: i16, seeds: u64) -> (u32, u32) {
        let mut e = Engine::new();
        e.apply(&Command::NewCareer {
            input: default_input(17, Position::St),
        })
        .unwrap();
        let mut state = e.state.unwrap();
        let me = state.career.player;
        // A starter, so that he is on the pitch from the kick-off.
        let p = state.players.get_mut(&me).unwrap();
        p.state.form = 95.0;
        p.state.coach_confidence = 95.0;
        let fixture = state
            .competition
            .fixtures
            .iter()
            .find(|f| f.home == state.club || f.away == state.club)
            .unwrap();
        let home = state.club_by_id(fixture.home);
        let away = state.club_by_id(fixture.away);
        let side = if fixture.home == state.club {
            Side::Home
        } else {
            Side::Away
        };
        let mut settings = state.career.settings.clone();
        settings.auto_qte = false;
        let bal = &GameData::embedded().balancing;
        let (mut direct, mut total) = (0, 0);
        for seed in 0..seeds {
            let mut m = MatchSession::new(
                seed,
                fixture,
                home,
                away,
                &state.players,
                Some(me),
                &settings,
                45,
            );
            m.ensure_qte_plan(bal);
            m.phase = m.total_phases - 1;
            // One goal for one side only; the number of goals is the same.
            m.goals[side.idx()] = u8::from(goal_diff > 0);
            m.goals[side.other().idx()] = u8::from(goal_diff < 0);
            m.qte_plan.as_mut().unwrap().retry_after = 0;
            assert!(m.try_planned_intervention(side, &state.players, bal));
            total += 1;
            if matches!(
                m.pending.as_ref().unwrap().view.situation,
                InBoxChance | CrossIncoming
            ) {
                direct += 1;
            }
        }
        (direct, total)
    }

    #[test]
    fn the_engine_opens_more_direct_chances_when_trailing_than_when_leading_late() {
        let (trailing, n1) = planned_chances(-1, 400);
        let (leading, n2) = planned_chances(1, 400);
        // One QTE moment per due window in both cases.
        assert_eq!(n1, n2);
        assert!(
            trailing > leading + 20,
            "trailing {trailing} vs leading {leading} direct chances out of {n1}"
        );
    }
}

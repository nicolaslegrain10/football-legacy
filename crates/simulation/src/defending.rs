//! Resolution of defensive and goalkeeper interventions.
//!
//! Every outcome is recorded as match events and statistics through the same
//! helpers as the rest of the engine (shots, saves, fouls, cards).

use crate::defensive_qte::{zone_of, Verdict};
use crate::intervention::PendingIntervention;
use crate::match_engine::{w_shooter, MatchSession, Players, ShotOrigin};
use fl_domain::matchday::*;
use fl_domain::player::Position;
use fl_domain::{Attr, PlayerId};

/// Verdict imposed by a manual defensive gesture (`None` in automatic modes).
fn verdict(p: &PendingIntervention) -> Option<Verdict> {
    p.defence.map(|r| r.verdict).filter(|v| *v != Verdict::Play)
}

/// Returns (outcome, xG faced or created, follow-up situation).
#[allow(clippy::too_many_arguments)]
pub fn resolve(
    s: &mut MatchSession,
    p: &PendingIntervention,
    action: ActionKind,
    q: f32,
    zone: Option<u8>,
    skill: f32,
    idx: f32,
    players: &Players,
) -> (OutcomeKind, f32, Option<SituationKind>) {
    use ActionKind::*;
    match action {
        Dive | StayCentral | RushOut | Claim | Punch => {
            keeper(s, p, action, q, zone, skill, idx, players)
        }
        QuickThrow | LongKick | SlowDown => distribution(s, p, action, idx, players),
        _ => outfield(s, p, action, q, idx, players),
    }
}

fn shooter(s: &mut MatchSession, p: &PendingIntervention, att: Side) -> Option<PlayerId> {
    let on_pitch =
        |s: &MatchSession, id: PlayerId| s.sides[att.idx()].on_pitch.iter().any(|o| o.id == id);
    match p.view.opponent {
        Some(id) if on_pitch(s, id) => Some(id),
        _ => s.pick_player(att, w_shooter, None),
    }
}

fn finishing(players: &Players, id: PlayerId, header: bool) -> f32 {
    let a = &players[&id].attributes;
    if header {
        a.weighted(&[(Attr::Heading, 1.0), (Attr::Positioning, 0.5)])
    } else {
        a.weighted(&[(Attr::Finishing, 1.0), (Attr::Composure, 0.5)])
    }
}

/// Opponent shot after the character failed to stop the move.
fn conceded_shot(
    s: &mut MatchSession,
    att: Side,
    shooter: PlayerId,
    xg: f32,
    header: bool,
    players: &Players,
) -> OutcomeKind {
    let def = att.other();
    let gk = s
        .keeper_of(def)
        .map(|k| {
            players[&k]
                .attributes
                .weighted(Position::Gk.key_attributes())
        })
        .unwrap_or(0.1);
    let fin = finishing(players, shooter, header);
    let p_goal = (xg * (1.0 + (fin - 0.4) * 1.1) * (1.0 - (gk - 0.4))).clamp(0.01, 0.85);
    let origin = if header {
        ShotOrigin::Header
    } else {
        ShotOrigin::OpenPlay
    };
    if s.record_shot(att, shooter, None, xg, p_goal, origin, false) {
        OutcomeKind::GoalConceded
    } else {
        OutcomeKind::ShotConceded
    }
}

fn outfield(
    s: &mut MatchSession,
    p: &PendingIntervention,
    action: ActionKind,
    q: f32,
    idx: f32,
    players: &Players,
) -> (OutcomeKind, f32, Option<SituationKind>) {
    use ActionKind::*;
    let me = s.protagonist.expect("pending implies protagonist");
    let my_side = p.side;
    let att = my_side.other();
    let minute = p.view.minute;
    let Some(opp) = shooter(s, p, att) else {
        return (OutcomeKind::NoEffect, 0.0, None);
    };
    let situation = p.view.situation;
    let base_xg = match situation {
        SituationKind::AttackerDribbling => 0.2,
        SituationKind::ThroughBallDefence => 0.32,
        SituationKind::AerialDuel => 0.13,
        _ => 0.1,
    };
    let safe = matches!(action, Jockey | TrackRunner | BoxOut | CloseDown);
    let p_ok = if safe {
        0.25 + 0.5 * idx
    } else {
        0.12 + 0.78 * idx
    }
    .clamp(0.05, 0.92);
    let duel = !matches!(action, Intercept | TrackRunner);
    if duel {
        s.sides[my_side.idx()].stats.duels += 1;
        s.sides[att.idx()].stats.duels += 1;
        s.line(me).duels += 1;
        s.line(opp).duels += 1;
    }
    let forced = verdict(p);
    let won = match forced {
        Some(_) => false,
        None => s.rng.chance(p_ok),
    };
    if won {
        if duel {
            s.sides[my_side.idx()].stats.duels_won += 1;
            s.line(me).duels_won += 1;
        }
        match action {
            BlockShot => {
                // The shot is taken and blocked: it counts for the shooter.
                s.sides[att.idx()].stats.shots += 1;
                s.sides[att.idx()].stats.xg += base_xg;
                let l = s.line(opp);
                l.shots += 1;
                l.xg += base_xg;
                s.line(me).tackles += 1;
                s.push_event(
                    minute,
                    att,
                    MatchEventKind::ShotBlocked,
                    Some(opp),
                    Some(me),
                    Some(base_xg),
                    true,
                );
                if s.rng.chance(0.35) {
                    s.sides[att.idx()].stats.corners += 1;
                    s.push_event(minute, att, MatchEventKind::Corner, None, None, None, false);
                }
                (OutcomeKind::Blocked, base_xg, None)
            }
            ClearHeader | BoxOut | CloseDown | Jockey => {
                s.line(me).tackles += 1;
                s.push_event(
                    minute,
                    my_side,
                    MatchEventKind::Interception,
                    Some(me),
                    Some(opp),
                    None,
                    true,
                );
                (OutcomeKind::Cleared, 0.0, None)
            }
            _ => {
                s.sides[my_side.idx()].stats.interceptions += 1;
                if action == Intercept || action == TrackRunner {
                    s.line(me).interceptions += 1;
                } else {
                    s.line(me).tackles += 1;
                }
                s.push_event(
                    minute,
                    my_side,
                    MatchEventKind::Interception,
                    Some(me),
                    Some(opp),
                    None,
                    true,
                );
                (OutcomeKind::BallWon, 0.0, None)
            }
        }
    } else {
        if duel {
            s.sides[att.idx()].stats.duels_won += 1;
            let l = s.line(opp);
            l.duels_won += 1;
        }
        let foul_p = match action {
            SlidingTackle => 0.5,
            StandingTackle => 0.25,
            ClearHeader | BoxOut => 0.1,
            _ => 0.04,
        };
        let foul = match forced {
            Some(Verdict::Foul) => true,
            Some(_) => false,
            None => s.rng.chance(foul_p),
        };
        if foul {
            let in_box = matches!(
                situation,
                SituationKind::AerialDuel | SituationKind::ShotToBlock
            ) || (situation == SituationKind::AttackerDribbling && s.rng.chance(0.25));
            s.foul(my_side, me, opp, minute, action == SlidingTackle);
            if in_box && s.rng.chance(0.45) {
                s.award_penalty(att, players);
                return (OutcomeKind::PenaltyConceded, 0.76, None);
            }
            if s.rng.chance(0.3) {
                let bal = &crate::data::GameData::embedded().balancing;
                s.npc_shot_from(att, players, bal, opp, None, ShotOrigin::FreeKick);
            }
            return (OutcomeKind::FoulConceded, 0.0, None);
        }
        // The move goes on: safe options limit the danger, missed tackles increase it.
        let mult = if safe { 0.6 } else { 1.25 - 0.35 * q };
        let xg = (base_xg * mult).clamp(0.02, 0.6);
        let header = situation == SituationKind::AerialDuel;
        let out = conceded_shot(s, att, opp, xg, header, players);
        (out, xg, None)
    }
}

/// Probability that the keeper keeps out an on-target shot, from the zone read.
fn save_factor(dive_zone: Option<u8>, shot_zone: u8, q: f32, skill: f32, central: bool) -> f32 {
    let read = match dive_zone {
        _ if central => {
            if shot_zone % 3 == 1 {
                0.7
            } else {
                0.22
            }
        }
        Some(z) if z == shot_zone => 0.72 + 0.2 * q,
        Some(z) if z % 3 == shot_zone % 3 => 0.42 + 0.2 * q,
        Some(z) if z / 3 == shot_zone / 3 => 0.2 + 0.1 * q,
        _ => 0.08,
    };
    (read * (0.6 + 0.6 * skill)).clamp(0.02, 0.95)
}

#[allow(clippy::too_many_arguments)]
fn keeper(
    s: &mut MatchSession,
    p: &PendingIntervention,
    action: ActionKind,
    q: f32,
    zone: Option<u8>,
    skill: f32,
    idx: f32,
    players: &Players,
) -> (OutcomeKind, f32, Option<SituationKind>) {
    use ActionKind::*;
    let me = s.protagonist.expect("pending implies protagonist");
    let my_side = p.side;
    let att = my_side.other();
    let minute = p.view.minute;
    let situation = p.view.situation;
    let Some(opp) = shooter(s, p, att) else {
        return (OutcomeKind::NoEffect, 0.0, None);
    };
    let fin = finishing(players, opp, situation == SituationKind::KeeperCross);
    let forced = verdict(p);
    if action == RushOut && forced == Some(Verdict::Foul) {
        // Came out late and took the attacker: penalty.
        s.foul(my_side, me, opp, minute, true);
        s.award_penalty(att, players);
        return (OutcomeKind::PenaltyConceded, 0.76, None);
    }

    if situation == SituationKind::KeeperCross {
        let p_ok = (0.2 + 0.72 * idx).clamp(0.05, 0.92);
        if s.rng.chance(p_ok) {
            if action == Claim {
                s.line(me).saves += 1;
                s.sides[my_side.idx()].stats.saves += 1;
            }
            s.push_event(
                minute,
                my_side,
                MatchEventKind::Interception,
                Some(me),
                None,
                None,
                true,
            );
            return (OutcomeKind::Cleared, 0.0, None);
        }
        let xg = 0.22 + (1.0 - q) * 0.1;
        let out = conceded_shot(s, att, opp, xg, true, players);
        return (out, xg, None);
    }

    // Where the shooter aims (hidden): low corners most often.
    let shot_zone = s
        .rng
        .weighted_index(&[0.12, 0.08, 0.12, 0.26, 0.16, 0.26])
        .unwrap_or(3) as u8;
    // A manual dive faces the shot the player saw.
    let shot_zone = match (
        p.defence,
        p.view.qte.as_ref().and_then(|q| q.defence.as_ref()),
    ) {
        (Some(_), Some(DefenceCue::Save { aim_x, aim_y, .. })) => zone_of(*aim_x, *aim_y),
        _ => shot_zone,
    };
    let (xg, origin) = match situation {
        SituationKind::PenaltyAgainst => (0.76, ShotOrigin::Penalty),
        SituationKind::KeeperOneOnOne => (0.38, ShotOrigin::OpenPlay),
        _ => {
            let close = p.view.tags.contains(&ContextTag::ShooterCloseRange);
            (
                if close {
                    s.rng.range_f32(0.18, 0.38)
                } else {
                    s.rng.range_f32(0.05, 0.16)
                },
                ShotOrigin::OpenPlay,
            )
        }
    };
    let save = match (action, p.defence) {
        // Dived too late or too early, or left the near post open.
        _ if forced.is_some() => 0.0,
        (Dive, Some(r)) => ((0.2 + 0.72 * r.quality) * (0.6 + 0.6 * skill)).clamp(0.02, 0.95),
        (RushOut, _) => (0.15 + 0.75 * idx).clamp(0.05, 0.9),
        (StayCentral, _) => save_factor(None, shot_zone, q, skill, true),
        _ => save_factor(zone, shot_zone, q, skill, false),
    };
    // On-target probability depends on the shooter; the keeper only stops on-target shots.
    let on_target = match origin {
        ShotOrigin::Penalty => 0.9,
        _ => (0.45 + fin * 0.35 + xg * 0.4).clamp(0.3, 0.92),
    };
    let p_goal = (on_target * (1.0 - save)).clamp(0.01, 0.92);
    let before = s.events.len();
    let goal = if forced.is_some() {
        // Beaten by the gesture: no save is possible. On target it is a
        // goal, otherwise it goes wide; the keeper is never credited a save.
        if s.rng.chance(p_goal) {
            s.record_shot(att, opp, None, xg, 1.0, origin, true)
        } else {
            record_wide(s, att, opp, xg, origin);
            false
        }
    } else {
        s.record_shot(att, opp, None, xg, p_goal, origin, true)
    };
    let last = s.events[before..]
        .iter()
        .rev()
        .find(|e| e.player == Some(opp))
        .cloned();
    let outcome = if goal {
        OutcomeKind::GoalConceded
    } else {
        match last.map(|e| (e.kind, e.secondary.is_some())) {
            Some((MatchEventKind::ShotSaved, _)) | Some((MatchEventKind::PenaltyMissed, true)) => {
                OutcomeKind::KeeperSave
            }
            Some((MatchEventKind::ShotBlocked, _)) => OutcomeKind::Cleared,
            _ => OutcomeKind::Wide,
        }
    };
    let chain = (outcome == OutcomeKind::KeeperSave && s.rng.chance(0.6))
        .then_some(SituationKind::KeeperDistribution);
    (outcome, xg, chain)
}

/// A shot that beat the keeper but missed the target: counted like any
/// shot, recorded as wide (a missed penalty without a save).
fn record_wide(s: &mut MatchSession, att: Side, shooter: PlayerId, xg: f32, origin: ShotOrigin) {
    let minute = s.minute();
    s.sides[att.idx()].stats.shots += 1;
    s.sides[att.idx()].stats.xg += xg;
    let l = s.line(shooter);
    l.shots += 1;
    l.xg += xg;
    if xg >= 0.3 && origin == ShotOrigin::OpenPlay {
        s.push_event(
            minute,
            att,
            MatchEventKind::BigChance,
            Some(shooter),
            None,
            Some(xg),
            true,
        );
    }
    let kind = if origin == ShotOrigin::Penalty {
        MatchEventKind::PenaltyMissed
    } else {
        MatchEventKind::ShotWide
    };
    s.push_event(minute, att, kind, Some(shooter), None, Some(xg), true);
}

fn distribution(
    s: &mut MatchSession,
    p: &PendingIntervention,
    action: ActionKind,
    idx: f32,
    players: &Players,
) -> (OutcomeKind, f32, Option<SituationKind>) {
    use ActionKind::*;
    let me = s.protagonist.expect("pending implies protagonist");
    let my_side = p.side;
    let p_ok = match action {
        // Marked or under-hit target: picked off.
        _ if verdict(p).is_some() => 0.0,
        SlowDown => 0.95,
        QuickThrow => (0.3 + 0.65 * idx).clamp(0.1, 0.95),
        _ => (0.25 + 0.6 * idx).clamp(0.1, 0.9),
    };
    s.sides[my_side.idx()].stats.passes += 1;
    s.line(me).passes += 1;
    if !s.rng.chance(p_ok) {
        return (OutcomeKind::LostBall, 0.0, None);
    }
    s.sides[my_side.idx()].stats.passes_completed += 1;
    s.line(me).passes_completed += 1;
    if action == QuickThrow && s.rng.chance(0.3) {
        // Fast counter-attack launched by the keeper.
        if let Some(shooter) = s.pick_player(my_side, w_shooter, Some(me)) {
            let bal = &crate::data::GameData::embedded().balancing;
            s.npc_shot_from(
                my_side,
                players,
                bal,
                shooter,
                Some(me),
                ShotOrigin::OpenPlay,
            );
            return (OutcomeKind::AssistChance, 0.0, None);
        }
    }
    (OutcomeKind::KeptPossession, 0.0, None)
}

//! Weekly training and non-linear progression.
//!
//! Growth depends on age, focus, intensity, club facilities, coach quality,
//! professionalism, a hidden development momentum (spurts / plateaus) and a
//! dynamic hidden potential with diminishing returns near the ceiling.

use crate::data::GameData;
use crate::rng::Rng;
use crate::state::GameState;
use crate::worldgen::archetype_boosts;
use fl_domain::career::*;
use fl_domain::player::{Archetype, Player, Position};
use fl_domain::{Attr, AttrGroup};

pub fn focus_attrs(f: TrainingFocus) -> &'static [Attr] {
    use Attr::*;
    match f {
        TrainingFocus::Finishing => &[
            Finishing,
            LongShots,
            Heading,
            Composure,
            Penalties,
            Positioning,
        ],
        TrainingFocus::Technique => &[
            BallControl,
            Dribbling,
            Technique,
            Agility,
            Balance,
            FreeKicks,
        ],
        TrainingFocus::Playmaking => &[
            ShortPassing,
            LongPassing,
            Vision,
            Crossing,
            Creativity,
            Teamwork,
        ],
        TrainingFocus::Physical => &[
            Acceleration,
            Speed,
            Stamina,
            Strength,
            Coordination,
            Reactions,
        ],
        TrainingFocus::Mental => &[
            Anticipation,
            Concentration,
            Composure,
            PressureHandling,
            Positioning,
            Determination,
        ],
        TrainingFocus::Recovery => &[],
    }
}

pub fn age_factor(age: u8) -> f32 {
    match age {
        0..=17 => 1.0,
        18..=20 => 0.8,
        21..=24 => 0.5,
        25..=28 => 0.22,
        29..=31 => 0.04,
        _ => 0.0,
    }
}

/// Personal ceiling for one attribute, derived from the hidden potential and
/// the player's profile (position + archetype affinities).
pub fn ceiling(p: &Player, attr: Attr, archetype: Option<Archetype>) -> f32 {
    let is_gk = p.position == Position::Gk;
    let affinity = if attr.group() == AttrGroup::Goalkeeping && !is_gk {
        0.3
    } else if p.position.key_attributes().iter().any(|(a, _)| *a == attr)
        || archetype
            .map(|a| archetype_boosts(a).iter().any(|(x, _)| *x == attr))
            .unwrap_or(false)
    {
        1.06
    } else {
        0.86
    };
    (p.potential * affinity).clamp(20.0, 99.0)
}

pub fn headroom(v: f32, ceil: f32, exp: f32) -> f32 {
    (((ceil - v) / (ceil - 15.0).max(1.0)).clamp(0.0, 1.0)).powf(exp)
}

fn update_momentum(c: &mut Career, p: &Player, rng: &mut Rng) {
    if c.momentum_weeks_left > 0 {
        c.momentum_weeks_left -= 1;
        return;
    }
    let det = p.attributes.get(Attr::Determination) / 100.0;
    let young = p.age <= 16;
    let spurt = if young { 0.22 } else { 0.12 } + det * 0.1;
    let plateau = 0.18 - det * 0.08;
    let r = rng.f32();
    c.momentum = if r < spurt {
        rng.range_f32(1.35, 1.7)
    } else if r < spurt + plateau {
        rng.range_f32(0.35, 0.65)
    } else {
        rng.range_f32(0.85, 1.15)
    };
    c.momentum_weeks_left = rng.range_u32(3, 6) as u8;
}

/// Apply one week of training for the character. Returns the report shown to the player.
pub fn apply_week(s: &mut GameState) -> TrainingReport {
    let data = GameData::embedded();
    let tb = &data.balancing.training;
    let mut rng = Rng::stream(
        s.seed,
        "training",
        &[s.date.season as u64, s.date.week as u64],
    );
    let plan = s.career.plan.clone();
    let club = s.club_ref().clone();
    let me_id = s.career.player;
    let archetype = s.career.archetype;
    let bonus = s.career.training_bonus;
    s.career.training_bonus = 1.0;

    let pace = crate::calendar::season_pace(s.competition.weeks_in_season);
    let before = s.players[&me_id].clone();
    let mut notes = Vec::new();
    let mut career = s.career.clone();
    update_momentum(&mut career, &before, &mut rng);
    s.career = career;

    let injured = before.state.injury_weeks > 0;
    let intensity = match plan.intensity {
        Intensity::Light => tb.intensity_light,
        Intensity::Normal => tb.intensity_normal,
        Intensity::Intense => tb.intensity_intense,
    };
    let quality = 0.6 + club.facilities / 250.0 + club.coach.quality / 250.0;
    let prof = 0.75
        + (before.attributes.get(Attr::Professionalism)
            + before.attributes.get(Attr::Determination))
            / 400.0;
    let extra_mult = if plan.extra == ExtraActivity::ExtraSession {
        1.3
    } else {
        1.0
    };
    let morale_mult = 0.85 + before.state.morale / 333.0;
    let focus = focus_attrs(plan.focus);
    let momentum = s.career.momentum;

    let mut deltas = Vec::new();
    {
        let p = s.players.get_mut(&me_id).expect("protagonist");
        if !injured && plan.focus != TrainingFocus::Recovery {
            for attr in Attr::ALL {
                if attr.is_trait_like() && attr != Attr::Determination {
                    continue;
                }
                let in_focus = focus.contains(&attr);
                let ceil = ceiling(p, attr, Some(archetype));
                let v = p.attributes.get(attr);
                let mult = if in_focus {
                    tb.focus_multiplier * extra_mult
                } else {
                    tb.unfocused_multiplier
                };
                let mut g = tb.base_gain
                    * age_factor(p.age)
                    * mult
                    * intensity
                    * quality
                    * prof
                    * momentum
                    * bonus
                    * morale_mult
                    * pace
                    * headroom(v, ceil, tb.headroom_exponent);
                g += if in_focus { rng.normal() * 0.04 } else { 0.0 };
                if attr.group() == AttrGroup::Goalkeeping && p.position != Position::Gk {
                    g *= 0.1;
                }
                let g = g.max(0.0);
                if g > 0.0 {
                    p.attributes.add(attr, g);
                    if g >= 0.05 {
                        deltas.push(AttrDelta {
                            attr,
                            delta: (g * 100.0).round() / 100.0,
                        });
                    }
                }
            }
        }
    }
    deltas.sort_by(|a, b| b.delta.total_cmp(&a.delta));
    deltas.truncate(8);

    // Fatigue, recovery, injuries.
    let mut fatigue_delta = match plan.intensity {
        Intensity::Light => tb.fatigue_light,
        Intensity::Normal => tb.fatigue_normal,
        Intensity::Intense => tb.fatigue_intense,
    };
    if plan.focus == TrainingFocus::Recovery {
        fatigue_delta = -10.0;
        notes.push("training.note.recovery".to_string());
    }
    if injured {
        fatigue_delta = -12.0;
    }
    match plan.extra {
        ExtraActivity::ExtraSession => fatigue_delta += 6.0,
        ExtraActivity::Rest => fatigue_delta -= 8.0,
        _ => {}
    }
    let stamina = before.attributes.get(Attr::Stamina);
    fatigue_delta -= tb.weekly_recovery * (0.7 + stamina / 170.0);
    let mut morale_delta = 0.0;
    let mut school_delta = -0.6;
    let mut cc_delta = 0.0;
    match plan.intensity {
        Intensity::Intense => {
            cc_delta += 1.2;
            school_delta -= 0.8;
        }
        Intensity::Light => cc_delta -= 0.6,
        Intensity::Normal => cc_delta += 0.3,
    }
    match plan.extra {
        ExtraActivity::ExtraSession => {
            cc_delta += 1.5;
            school_delta -= 1.5;
            notes.push("training.note.extra_session".to_string());
        }
        ExtraActivity::Study => {
            school_delta += 3.0;
            s.career.family = (s.career.family + 0.8).min(100.0);
        }
        ExtraActivity::Friends => {
            morale_delta += 5.0;
            school_delta -= 0.4;
            let mates: Vec<_> = club.squad.iter().copied().filter(|x| *x != me_id).collect();
            for _ in 0..2 {
                if let Some(m) = rng.pick(&mates) {
                    let r = s.career.relationships.entry(*m).or_default();
                    r.affinity = (r.affinity + 3.0).min(100.0);
                }
            }
        }
        ExtraActivity::Rest => morale_delta += 1.5,
    }
    if injured {
        notes.push("training.note.injured".to_string());
        cc_delta = 0.0;
    }
    let prof_n = before.attributes.get(Attr::Professionalism) / 100.0;
    cc_delta += (prof_n - 0.5) * 1.0;

    {
        let p = s.players.get_mut(&me_id).expect("protagonist");
        let st = &mut p.state;
        st.fatigue = (st.fatigue + fatigue_delta).clamp(0.0, 100.0);
        st.morale = (st.morale + morale_delta).clamp(0.0, 100.0);
        st.coach_confidence = (st.coach_confidence + cc_delta).clamp(0.0, 100.0);
        if st.injury_weeks > 0 {
            st.injury_weeks -= 1;
        }
        st.cohesion = (st.cohesion
            + if plan.extra == ExtraActivity::Friends {
                4.0
            } else {
                0.5
            })
        .min(100.0);
        // Injury risk when overloaded.
        if st.injury_weeks == 0 && st.fatigue > tb.injury_fatigue_threshold {
            let risk =
                (st.fatigue - tb.injury_fatigue_threshold) * tb.injury_chance_per_point * pace;
            if rng.chance(risk) {
                st.injury_weeks = rng.range_u32(1, 3) as u8;
                notes.push("training.note.injury".to_string());
            }
        }
        if st.fatigue > 65.0 {
            notes.push("training.note.tired".to_string());
        }
        // Hidden potential drifts with behaviour: not a destiny.
        let det = p.attributes.get(Attr::Determination);
        let pro = p.attributes.get(Attr::Professionalism);
        let mut drift = (det + pro - 100.0) / 2500.0 + rng.normal() * 0.12;
        if plan.intensity == Intensity::Intense && p.state.fatigue < 70.0 {
            drift += 0.03;
        }
        if p.state.morale < 30.0 {
            drift -= 0.05;
        }
        p.potential = (p.potential + drift * age_factor(p.age)).clamp(35.0, 99.0);
    }
    s.career.school = (s.career.school + school_delta).clamp(0.0, 100.0);
    if s.career.momentum > 1.3 {
        notes.push("training.note.spurt".to_string());
    } else if s.career.momentum < 0.7 {
        notes.push("training.note.plateau".to_string());
    }

    TrainingReport {
        season: s.date.season,
        week: s.date.week,
        plan,
        deltas,
        fatigue_delta,
        morale_delta,
        school_delta,
        coach_confidence_delta: cc_delta,
        notes,
    }
}

/// Aggregated weekly progression for every non-player character.
pub fn npc_week(s: &mut GameState) {
    let tb = &GameData::embedded().balancing.training;
    let me = s.career.player;
    let mut rng = Rng::stream(
        s.seed,
        "npc-growth",
        &[s.date.season as u64, s.date.week as u64],
    );
    let pace = crate::calendar::season_pace(s.competition.weeks_in_season);
    let facilities: std::collections::BTreeMap<_, _> = s
        .clubs
        .iter()
        .map(|c| (c.id, (c.facilities, c.coach.quality)))
        .collect();
    for p in s.players.values_mut() {
        if p.id == me || p.retired {
            continue;
        }
        let (fac, cq) = p
            .club
            .and_then(|c| facilities.get(&c).copied())
            .unwrap_or((40.0, 50.0));
        let quality = 0.6 + fac / 250.0 + cq / 250.0;
        let keys: Vec<Attr> = p.position.key_attributes().iter().map(|x| x.0).collect();
        for attr in Attr::ALL {
            if attr.is_trait_like() {
                continue;
            }
            let k = if keys.contains(&attr) { 1.7 } else { 0.35 };
            let ceil = ceiling(p, attr, None);
            let g = tb.npc_weekly_gain
                * pace
                * k
                * quality
                * age_factor(p.age)
                * headroom(p.attributes.get(attr), ceil, tb.headroom_exponent)
                * rng.range_f32(0.6, 1.4);
            if g > 0.0 {
                p.attributes.add(attr, g);
            }
        }
        let st = &mut p.state;
        st.fatigue = (st.fatigue - tb.weekly_recovery * 0.9).max(5.0);
        st.form += (50.0 - st.form) * 0.08;
    }
}

/// Learning from match minutes.
pub fn match_experience(
    p: &mut Player,
    minutes: u8,
    total: u8,
    rating: f32,
    archetype: Option<Archetype>,
    pace: f32,
) {
    let tb = &GameData::embedded().balancing.training;
    if minutes == 0 {
        return;
    }
    let share = minutes as f32 / total.max(1) as f32;
    let perf = (0.6 + (rating - 6.0) * 0.3).max(0.2);
    let keys: Vec<Attr> = p.position.key_attributes().iter().map(|x| x.0).collect();
    for attr in keys
        .into_iter()
        .chain([Attr::Composure, Attr::Anticipation])
    {
        let ceil = ceiling(p, attr, archetype);
        let g = tb.match_experience_gain
            * pace
            * share
            * perf
            * age_factor(p.age)
            * headroom(p.attributes.get(attr), ceil, tb.headroom_exponent);
        p.attributes.add(attr, g);
    }
    p.state.experience += minutes as f32 / 10.0;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn headroom_diminishes() {
        assert!(headroom(40.0, 80.0, 1.6) > headroom(70.0, 80.0, 1.6));
        assert_eq!(headroom(85.0, 80.0, 1.6), 0.0);
    }

    #[test]
    fn age_factor_is_monotonic() {
        let mut last = f32::MAX;
        for a in 13..40 {
            let f = age_factor(a);
            assert!(f <= last);
            last = f;
        }
    }
}

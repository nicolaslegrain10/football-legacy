//! Player attributes. Internally stored on a 0–100 continuous scale so that small
//! weekly gains accumulate; presented to the player as integers.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use ts_rs::TS;

pub const ATTR_MIN: f32 = 1.0;
pub const ATTR_MAX: f32 = 99.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Attr {
    // Technical
    BallControl,
    Dribbling,
    ShortPassing,
    LongPassing,
    Crossing,
    Finishing,
    LongShots,
    Heading,
    Tackling,
    Interceptions,
    FreeKicks,
    Penalties,
    Technique,
    // Physical
    Acceleration,
    Speed,
    Stamina,
    Agility,
    Balance,
    Coordination,
    Reactions,
    Strength,
    // Mental
    Vision,
    Anticipation,
    Positioning,
    Concentration,
    Composure,
    Determination,
    Leadership,
    Teamwork,
    Creativity,
    Consistency,
    Adaptability,
    Professionalism,
    PressureHandling,
    // Goalkeeping
    GkReflexes,
    GkHandling,
    GkPositioning,
    GkRushingOut,
    GkDistribution,
    GkOneOnOne,
    GkReading,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum AttrGroup {
    Technical,
    Physical,
    Mental,
    Goalkeeping,
}

impl Attr {
    pub const ALL: [Attr; 41] = [
        Attr::BallControl,
        Attr::Dribbling,
        Attr::ShortPassing,
        Attr::LongPassing,
        Attr::Crossing,
        Attr::Finishing,
        Attr::LongShots,
        Attr::Heading,
        Attr::Tackling,
        Attr::Interceptions,
        Attr::FreeKicks,
        Attr::Penalties,
        Attr::Technique,
        Attr::Acceleration,
        Attr::Speed,
        Attr::Stamina,
        Attr::Agility,
        Attr::Balance,
        Attr::Coordination,
        Attr::Reactions,
        Attr::Strength,
        Attr::Vision,
        Attr::Anticipation,
        Attr::Positioning,
        Attr::Concentration,
        Attr::Composure,
        Attr::Determination,
        Attr::Leadership,
        Attr::Teamwork,
        Attr::Creativity,
        Attr::Consistency,
        Attr::Adaptability,
        Attr::Professionalism,
        Attr::PressureHandling,
        Attr::GkReflexes,
        Attr::GkHandling,
        Attr::GkPositioning,
        Attr::GkRushingOut,
        Attr::GkDistribution,
        Attr::GkOneOnOne,
        Attr::GkReading,
    ];

    pub fn group(self) -> AttrGroup {
        use Attr::*;
        match self {
            BallControl | Dribbling | ShortPassing | LongPassing | Crossing | Finishing
            | LongShots | Heading | Tackling | Interceptions | FreeKicks | Penalties
            | Technique => AttrGroup::Technical,
            Acceleration | Speed | Stamina | Agility | Balance | Coordination | Reactions
            | Strength => AttrGroup::Physical,
            Vision | Anticipation | Positioning | Concentration | Composure | Determination
            | Leadership | Teamwork | Creativity | Consistency | Adaptability | Professionalism
            | PressureHandling => AttrGroup::Mental,
            GkReflexes | GkHandling | GkPositioning | GkRushingOut | GkDistribution
            | GkOneOnOne | GkReading => AttrGroup::Goalkeeping,
        }
    }

    /// Mental "personality" attributes evolve slowly and mostly through events,
    /// not through drills.
    pub fn is_trait_like(self) -> bool {
        matches!(
            self,
            Attr::Determination | Attr::Professionalism | Attr::Leadership | Attr::Adaptability
        )
    }
}

/// Map of attribute → value. A `BTreeMap` keeps serialization order stable,
/// which matters for deterministic save checksums.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS, Default)]
#[ts(export)]
pub struct Attributes(pub BTreeMap<Attr, f32>);

impl Attributes {
    pub fn uniform(value: f32) -> Self {
        Self(Attr::ALL.iter().map(|a| (*a, value)).collect())
    }

    pub fn get(&self, a: Attr) -> f32 {
        self.0.get(&a).copied().unwrap_or(ATTR_MIN)
    }

    pub fn set(&mut self, a: Attr, v: f32) {
        self.0.insert(a, v.clamp(ATTR_MIN, ATTR_MAX));
    }

    pub fn add(&mut self, a: Attr, delta: f32) {
        let v = self.get(a) + delta;
        self.set(a, v);
    }

    /// Weighted average of a set of attributes, normalised to 0..1.
    pub fn weighted(&self, weights: &[(Attr, f32)]) -> f32 {
        let (mut sum, mut wsum) = (0.0, 0.0);
        for (a, w) in weights {
            sum += self.get(*a) * w;
            wsum += w;
        }
        if wsum <= 0.0 {
            0.0
        } else {
            sum / wsum / 100.0
        }
    }

    pub fn all_in_range(&self) -> bool {
        self.0
            .values()
            .all(|v| v.is_finite() && (ATTR_MIN..=ATTR_MAX).contains(v))
    }
}

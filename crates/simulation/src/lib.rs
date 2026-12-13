//! Football Legacy — deterministic simulation engine.
//!
//! Same initial configuration + same seed + same command sequence
//! ⇒ same result, for a given engine and data version.
//! No wall clock, no global RNG, no I/O.

pub mod autoplay;
pub mod cadence;
pub mod calendar;
pub mod career;
pub mod career_table;
pub mod data;
pub mod defending;
pub mod defensive_qte;
pub mod employment;
#[cfg(any(test, feature = "fault-injection"))]
pub mod fault;
pub mod game;
pub mod international;
pub mod intervention;
pub mod legacy;
pub mod life;
pub mod lifecycle;
pub mod match_engine;
pub mod narrative;
pub mod pyramid;
pub mod quick_match;
pub mod rng;
pub mod state;
pub mod tactical_state;
pub mod training;
pub mod worldgen;

pub use game::{replay, Engine};
pub use state::{GameState, ENGINE_VERSION, STATE_FORMAT};

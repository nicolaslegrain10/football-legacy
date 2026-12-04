//! Football Legacy — domain model.
//!
//! Pure data types shared by the simulation, persistence and IPC layers.
//! No I/O, no randomness, no clock.

pub mod attributes;
pub mod career;
pub mod contracts;
pub mod employment;
pub mod ids;
pub mod matchday;
pub mod player;
pub mod world;

pub use attributes::{Attr, AttrGroup, Attributes};
pub use ids::*;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contracts::Command;

    #[test]
    fn attributes_clamp_and_weight() {
        let mut a = Attributes::uniform(50.0);
        a.add(Attr::Finishing, 500.0);
        assert_eq!(a.get(Attr::Finishing), attributes::ATTR_MAX);
        assert!(a.all_in_range());
        let w = a.weighted(&[(Attr::Dribbling, 1.0)]);
        assert!((w - 0.5).abs() < 1e-6);
    }

    #[test]
    fn command_json_shape_is_tagged() {
        let json = serde_json::to_string(&Command::AdvanceWeek).unwrap();
        assert_eq!(json, r#"{"type":"advance_week"}"#);
        let c: Command =
            serde_json::from_str(r#"{"type":"resolve_event","choice":"help"}"#).unwrap();
        assert_eq!(
            c,
            Command::ResolveEvent {
                choice: "help".into()
            }
        );
    }

    #[test]
    fn every_attr_listed_once() {
        let mut v = Attr::ALL.to_vec();
        v.sort();
        v.dedup();
        assert_eq!(v.len(), Attr::ALL.len());
    }
}

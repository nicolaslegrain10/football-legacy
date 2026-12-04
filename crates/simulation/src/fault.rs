//! Fault injection for resilience tests (FOO-17). Compiled only for the
//! crate's own tests or with the `fault-injection` feature, never in a normal
//! build. Faults are armed per thread, so parallel tests do not interfere.

use fl_domain::contracts::Command;
use std::cell::RefCell;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fault {
    /// `advance_until` returns an error at the start of step `n` (0-based),
    /// after the previous steps have modified the state.
    FailAdvanceStep(usize),
    /// The engine panics after the handler of this command (serde tag, e.g.
    /// `"advance_week"`) has modified the state, before it is committed.
    PanicOn(String),
}

thread_local! {
    static ARMED: RefCell<Option<Fault>> = const { RefCell::new(None) };
}

/// Arm a fault on the current thread (replaces any previous one).
pub fn arm(fault: Fault) {
    ARMED.with(|f| *f.borrow_mut() = Some(fault));
}

/// Disarm the fault of the current thread.
pub fn disarm() {
    ARMED.with(|f| *f.borrow_mut() = None);
}

fn armed() -> Option<Fault> {
    ARMED.with(|f| f.borrow().clone())
}

pub(crate) fn advance_step(step: usize) -> Result<(), String> {
    match armed() {
        Some(Fault::FailAdvanceStep(n)) if n == step => {
            Err(format!("injected failure at advance step {step}"))
        }
        _ => Ok(()),
    }
}

pub(crate) fn before_commit(cmd: &Command) {
    if let Some(Fault::PanicOn(tag)) = armed() {
        if command_tag(cmd) == tag {
            panic!("injected panic on command {tag}");
        }
    }
}

/// The serde tag of a command (`{"type": …}`).
pub fn command_tag(cmd: &Command) -> String {
    serde_json::to_value(cmd)
        .ok()
        .and_then(|v| v.get("type").and_then(|t| t.as_str()).map(String::from))
        .unwrap_or_default()
}

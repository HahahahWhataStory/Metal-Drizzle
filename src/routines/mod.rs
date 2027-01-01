//! Routines translated from the original, grouped by purpose.
use crate::{machine::Hardware, play::Locals};
mod actors;
pub mod at;
mod common;
mod effects;
mod events;
mod hooks;
mod modes;
mod scripts;
pub mod tables;
pub(crate) fn dispatch(h: &mut Hardware, r: &mut Locals, entry: u16) -> u16 {
    match entry {
        at::MODES_8310..=at::MODES_BE26 => modes::dispatch(h, r, entry),
        at::RUN_SCRIPT..=at::SCRIPTS_9A38 => scripts::dispatch(h, r, entry),
        at::SECONDARY_UPDATES_14..=at::ACTORS_BC19 => actors::dispatch(h, r, entry),
        at::HOOKS_A7C8..=at::HOOKS_BEF7 => hooks::dispatch(h, r, entry),
        at::EVENTS_SERVICE_05..=at::EVENTS_BE21 => events::dispatch(h, r, entry),
        at::BOSS_02..=at::EFFECTS_BD7B => effects::dispatch(h, r, entry),
        at::COMMON_CC5B..=at::API_SUPPRESS_VIDEO => common::dispatch(h, r, entry),
        _ => at::NOWHERE,
    }
}

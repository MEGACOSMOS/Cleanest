//! The Cleanest engine. It has no user interface and never prompts: callers decide what to
//! remove, and every long operation takes a [`Cancel`] flag and reports progress by callback.

pub mod command;
pub mod discover;
pub mod export;
pub mod icon;
pub mod leftovers;
pub mod model;
pub mod names;
pub mod platform;
pub mod settings;
pub mod startup;
pub mod uninstall;

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

pub use model::*;

/// A cheaply cloneable cancellation flag shared between the caller and a running operation.
#[derive(Clone, Debug, Default)]
pub struct Cancel(Arc<AtomicBool>);

impl Cancel {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn cancel(&self) {
        self.0.store(true, Ordering::Release);
    }

    pub fn is_cancelled(&self) -> bool {
        self.0.load(Ordering::Acquire)
    }
}

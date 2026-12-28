// SPDX-License-Identifier: MIT OR Apache-2.0
//! The installer's Place step for files and environment files (the third of the
//! installer's three steps).
//!
//! **Pre-1.0: this module may change in any 0.x release.** It ships in 0.1.0 because the Humboldt installer is its first user.
//!
//! A thin step over the delivery functions (`plan`, `apply`, `verify`): the same four calls as the other steps
//! (`probe`, `plan`, `apply`, `read_back`), plus the fingerprint (each
//! placement's state) that makes `apply` refuse a plan when a state has changed. It never asks, prints or
//! logs, and carries names, indexes, versions and classes only: never a value.
//! Placing to a Cloudflare Worker is the `cloudflare` submodule (feature `cloudflare`).

use crate::deliver::{self, Action, DeliverError, Ledger, Placement, State};
use crate::store::Store;
use std::fmt;

/// Why the step could not go on. A class only.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum PlaceError {
    /// A placement's state changed since the plan was made: plan again.
    StalePlan,
}

impl fmt::Display for PlaceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a placement's state changed since the plan was made: plan again")
    }
}

impl std::error::Error for PlaceError {}

/// What each placement's target holds right now. Names no value.
pub fn probe_place(
    store: &dyn Store,
    ledger: &Ledger,
    placements: &[Placement],
) -> Vec<(usize, State)> {
    deliver::verify(store, ledger, placements)
}

/// A plan: what `apply` will do for each placement, and the probe it was made
/// from (the fingerprint `apply` checks).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlacePlan {
    placements: Vec<Placement>,
    probe: Vec<(usize, State)>,
    actions: Vec<(usize, Action)>,
}

impl PlacePlan {
    /// What will be done for each placement, by index.
    pub fn actions(&self) -> &[(usize, Action)] {
        &self.actions
    }

    /// Nothing to do: `apply` would write nothing.
    pub fn is_noop(&self) -> bool {
        self.actions.iter().all(|(_, a)| *a == Action::Unchanged)
    }
}

/// Turn the placements into a plan. Reads the store and the targets; writes nothing.
pub fn plan_place(store: &dyn Store, ledger: &Ledger, placements: Vec<Placement>) -> PlacePlan {
    let probe = probe_place(store, ledger, &placements);
    let actions = deliver::plan(store, ledger, &placements);
    PlacePlan {
        placements,
        probe,
        actions,
    }
}

/// What `apply` did. Counts, and the failures by index with their class.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PlaceApplied {
    /// Targets written.
    pub placed: u32,
    /// Targets already holding the latest value, left alone.
    pub unchanged: u32,
    /// Placements that failed: the index and why. A target that could not be written
    /// is as it was; see [`deliver::apply`] for a ledger that could not be written.
    pub failed: Vec<(usize, DeliverError)>,
}

/// Do exactly the plan, if every placement is still in the [`State`] it was in
/// when the plan was made. Only the states are compared: a change that leaves
/// them the same (a newer version for a missing target, a second hand edit of a
/// drifted one) does not refuse the plan. A placement that needs nothing is not
/// written (its file is not touched); one that fails does not stop the others.
pub fn apply_place(
    store: &dyn Store,
    ledger: &mut Ledger,
    plan: &PlacePlan,
) -> Result<PlaceApplied, PlaceError> {
    if probe_place(store, ledger, &plan.placements) != plan.probe {
        return Err(PlaceError::StalePlan);
    }
    let mut report = PlaceApplied::default();
    let mut todo = Vec::new();
    let mut index_of = Vec::new();
    for (i, action) in &plan.actions {
        if *action == Action::Unchanged {
            report.unchanged += 1;
        } else {
            todo.push(plan.placements[*i].clone());
            index_of.push(*i);
        }
    }
    for o in deliver::apply(store, ledger, &todo) {
        match o.result {
            Ok(_) => report.placed += 1,
            Err(e) => report.failed.push((index_of[o.index], e)),
        }
    }
    Ok(report)
}

/// Prove the result by reading it back: one state per placement. The step went
/// well when every state is [`State::InSync`].
pub fn read_back_place(
    store: &dyn Store,
    ledger: &Ledger,
    placements: &[Placement],
) -> Vec<(usize, State)> {
    deliver::verify(store, ledger, placements)
}

/// The Place step for a Cloudflare Worker (needs the `cloudflare` feature).
///
/// The same four calls and fingerprint as the file step. Worker secrets are
/// write-only, so a probe says set, unset or stale (by the ledger), never what
/// the value is. The token is a stored secret named by the caller; it is read
/// from the store per call and never appears in a plan, a report or an error.
#[cfg(feature = "cloudflare")]
pub mod cloudflare {
    use crate::cloudflare::{self as cf, CloudflareError, CloudflareWorker, Mapping};
    use crate::deliver::{Action, Ledger, State};
    use crate::store::Store;
    use std::fmt;

    /// Why the step could not go on. A class only.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    #[non_exhaustive]
    pub enum CloudflarePlaceError {
        /// A mapping's state changed since the plan was made: plan again.
        StalePlan,
        /// The step failed; [`cf::apply`] says after which errors the secrets may already have
        /// been sent.
        Cloudflare(CloudflareError),
    }

    impl From<CloudflareError> for CloudflarePlaceError {
        fn from(e: CloudflareError) -> Self {
            CloudflarePlaceError::Cloudflare(e)
        }
    }

    impl fmt::Display for CloudflarePlaceError {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            match self {
                CloudflarePlaceError::StalePlan => {
                    f.write_str("a mapping's state changed since the plan was made: plan again")
                }
                CloudflarePlaceError::Cloudflare(e) => e.fmt(f),
            }
        }
    }

    impl std::error::Error for CloudflarePlaceError {}

    /// What each mapping's Worker secret is right now: unset, stale or current
    /// (by the ledger). Reads the Worker's secret names; writes nothing.
    pub fn probe_cloudflare(
        store: &dyn Store,
        ledger: &Ledger,
        worker: &CloudflareWorker,
        token_name: &str,
        mappings: &[Mapping],
    ) -> Result<Vec<(usize, State)>, CloudflarePlaceError> {
        Ok(cf::verify(store, ledger, worker, token_name, mappings)?)
    }

    /// A plan: what `apply` will send, and the probe it was made from.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct CloudflarePlan {
        mappings: Vec<Mapping>,
        probe: Vec<(usize, State)>,
        actions: Vec<(usize, Action)>,
    }

    impl CloudflarePlan {
        /// What will be done for each mapping, by index.
        pub fn actions(&self) -> &[(usize, Action)] {
            &self.actions
        }

        /// Nothing to send.
        pub fn is_noop(&self) -> bool {
            self.actions.iter().all(|(_, a)| *a == Action::Unchanged)
        }
    }

    /// Turn the mappings into a plan. Reads, sends no value. Fails if the token
    /// cannot list the Worker's secrets (so `apply` would fail too).
    pub fn plan_cloudflare(
        store: &dyn Store,
        ledger: &Ledger,
        worker: &CloudflareWorker,
        token_name: &str,
        mappings: Vec<Mapping>,
    ) -> Result<CloudflarePlan, CloudflarePlaceError> {
        let probe = probe_cloudflare(store, ledger, worker, token_name, &mappings)?;
        let actions = cf::plan(store, ledger, worker, token_name, &mappings)?;
        Ok(CloudflarePlan {
            mappings,
            probe,
            actions,
        })
    }

    /// What `apply` did: counts only.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
    pub struct CloudflareApplied {
        /// Secrets sent, in one request (one new script version).
        pub sent: u32,
        /// Secrets already current, left alone.
        pub unchanged: u32,
    }

    /// Do exactly the plan, if every mapping is still in the [`State`] it was in
    /// when the plan was made (a change that leaves the states the same is not
    /// noticed). One request for all the secrets, and the ledger is written only
    /// after Cloudflare accepts it. [`cf::apply`] says after which errors the secrets may
    /// already have been sent.
    pub fn apply_cloudflare(
        store: &dyn Store,
        ledger: &mut Ledger,
        worker: &CloudflareWorker,
        token_name: &str,
        plan: &CloudflarePlan,
    ) -> Result<CloudflareApplied, CloudflarePlaceError> {
        let now = probe_cloudflare(store, ledger, worker, token_name, &plan.mappings)?;
        if now != plan.probe {
            return Err(CloudflarePlaceError::StalePlan);
        }
        let sent = cf::apply(store, ledger, worker, token_name, &plan.mappings)? as u32;
        Ok(CloudflareApplied {
            sent,
            unchanged: plan.mappings.len() as u32 - sent,
        })
    }

    /// Prove the result as far as a write-only target allows: one state per
    /// mapping. The step went well when every state is [`State::InSync`].
    pub fn read_back_cloudflare(
        store: &dyn Store,
        ledger: &Ledger,
        worker: &CloudflareWorker,
        token_name: &str,
        mappings: &[Mapping],
    ) -> Result<Vec<(usize, State)>, CloudflarePlaceError> {
        probe_cloudflare(store, ledger, worker, token_name, mappings)
    }
}

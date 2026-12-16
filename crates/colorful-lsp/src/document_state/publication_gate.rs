//! This module owns the FIFO queue shared by overlapping operations on one URI.
use std::sync::{Arc, Weak};

use dashmap::DashMap;
use tokio::sync::{Mutex, MutexGuard, TryLockError};
use tower_lsp::lsp_types::Url;

#[derive(Clone, Default)]
pub(super) struct PublicationGates {
    entries: Arc<DashMap<Url, Weak<PublicationGate>>>,
}

pub(super) struct PublicationGate {
    uri: Url,
    registry: PublicationGates,
    turn: Mutex<()>,
}

impl PublicationGates {
    // Waiters keep a URI's queue alive across the gap between close and open.
    // Release the map entry before any caller waits for its turn.
    pub(super) fn for_uri(&self, uri: &Url) -> Arc<PublicationGate> {
        let mut entry = self.entries.entry(uri.clone()).or_default();
        if let Some(gate) = entry.upgrade() {
            return gate;
        }
        let gate = Arc::new(PublicationGate {
            uri: uri.clone(),
            registry: self.clone(),
            turn: Mutex::new(()),
        });
        *entry = Arc::downgrade(&gate);
        gate
    }
}

impl PublicationGate {
    pub(super) async fn lock(&self) -> MutexGuard<'_, ()> {
        self.turn.lock().await
    }

    pub(super) fn try_lock(&self) -> Result<MutexGuard<'_, ()>, TryLockError> {
        self.turn.try_lock()
    }
}

impl Drop for PublicationGate {
    fn drop(&mut self) {
        // A new caller may already have replaced the expired weak reference.
        self.registry
            .entries
            .remove_if(&self.uri, |_, entry| std::ptr::eq(entry.as_ptr(), self));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn last_reference_reclaims_the_uri_without_removing_a_successor() {
        let registry = PublicationGates::default();
        let uri = Url::parse("file:///retired.txt").unwrap();
        let retiring = registry.for_uri(&uri);
        // Model a weak entry that has expired before its destructor runs.
        registry.entries.insert(uri.clone(), Weak::new());
        let successor = registry.for_uri(&uri);
        drop(retiring);
        assert!(Arc::ptr_eq(&successor, &registry.for_uri(&uri)));
        drop(successor);
        assert!(registry.entries.is_empty());
    }
}

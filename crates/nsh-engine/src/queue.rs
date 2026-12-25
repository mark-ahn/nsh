//! The engine's queue, whose senders also wake a host that has no engine
//! thread waiting on it ([`crate::LocalEngine::set_wake`]).

use std::sync::{Arc, OnceLock};

use crossbeam_channel::{Receiver, SendError};

type Wake = Arc<dyn Fn() + Send + Sync>;

pub(crate) struct Sender<T> {
    tx: crossbeam_channel::Sender<T>,
    /// Never set for an engine with a thread.
    wake: Arc<OnceLock<Wake>>,
}

impl<T> Clone for Sender<T> {
    fn clone(&self) -> Self {
        Self {
            tx: self.tx.clone(),
            wake: self.wake.clone(),
        }
    }
}

impl<T> Sender<T> {
    pub(crate) fn send(&self, message: T) -> Result<(), SendError<T>> {
        self.tx.send(message)?;
        if let Some(wake) = self.wake.get() {
            wake();
        }
        Ok(())
    }

    pub(crate) fn same_channel(&self, other: &Self) -> bool {
        self.tx.same_channel(&other.tx)
    }

    pub(crate) fn set_wake(&self, wake: Wake) {
        let _ = self.wake.set(wake);
    }
}

pub(crate) fn unbounded<T>() -> (Sender<T>, Receiver<T>) {
    let (tx, rx) = crossbeam_channel::unbounded();
    (
        Sender {
            tx,
            wake: Arc::default(),
        },
        rx,
    )
}

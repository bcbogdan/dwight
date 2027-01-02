use std::sync::{Arc, Mutex};

use tokio::sync::oneshot;

/// Decides when and how one kind of fake call is answered.
///
/// Answers at once until [`hold`](Self::hold) is called. Held calls can be released late, in any
/// order, with any reply, or never, which is how a lost reply looks to the caller.
pub struct Gate<T>(Arc<Mutex<State<T>>>);

struct State<T> {
    reply: Arc<T>,
    holding: bool,
    calls: Vec<Option<oneshot::Sender<T>>>,
}

impl<T> Clone for Gate<T> {
    fn clone(&self) -> Self {
        Self(Arc::clone(&self.0))
    }
}

impl<T: Clone + Send + Sync> Gate<T> {
    pub fn new(reply: T) -> Self {
        Self(Arc::new(Mutex::new(State {
            reply: Arc::new(reply),
            holding: false,
            calls: Vec::new(),
        })))
    }

    /// Changes the reply to later calls that are not held.
    pub fn reply_with(&self, reply: T) {
        let previous = std::mem::replace(&mut self.0.lock().unwrap().reply, Arc::new(reply));
        drop(previous);
    }

    pub fn hold(&self) {
        self.0.lock().unwrap().holding = true;
    }

    /// How many calls have arrived, whether or not they were answered.
    pub fn calls(&self) -> usize {
        self.0.lock().unwrap().calls.len()
    }

    /// Answers a held call, numbered from zero in order of arrival.
    pub fn release(&self, call: usize, reply: T) {
        let sender = self
            .0
            .lock()
            .unwrap()
            .calls
            .get_mut(call)
            .and_then(Option::take);
        // The caller may have given up, which is a case worth testing rather than an error.
        let _ = sender.expect("no such call is held").send(reply);
    }

    pub(super) async fn pass(&self) -> T {
        let call = {
            let mut state = self.0.lock().unwrap();
            if state.holding {
                let (sender, receiver) = oneshot::channel();
                state.calls.push(Some(sender));
                Err(receiver)
            } else {
                state.calls.push(None);
                Ok(Arc::clone(&state.reply))
            }
        };
        match call {
            Ok(reply) => T::clone(&reply),
            Err(held) => match held.await {
                Ok(reply) => reply,
                Err(_) => std::future::pending().await,
            },
        }
    }
}

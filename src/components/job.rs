//! Runs slow crypto (password hashing, key derivation) without hiding the spinner.

use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::utils::browser::{format_ms, next_paint, now_ms};

/// A finished computation and how long it took.
#[derive(Clone)]
pub struct Done<T> {
  pub result: Result<T, String>,
  pub took_ms: f64,
}

/// One slow computation at a time, with its latest result.
pub struct Job<T: Send + Sync + 'static> {
  pub busy: RwSignal<bool>,
  pub done: RwSignal<Option<Done<T>>>,
}

impl<T: Send + Sync + 'static> Clone for Job<T> {
  fn clone(&self) -> Self {
    *self
  }
}

impl<T: Send + Sync + 'static> Copy for Job<T> {}

impl<T: Send + Sync + 'static> Default for Job<T> {
  fn default() -> Self {
    Self {
      busy: RwSignal::new(false),
      done: RwSignal::new(None),
    }
  }
}

impl<T: Send + Sync + 'static> Job<T> {
  /// Runs `work` on the main thread, after the browser has drawn the spinner.
  pub fn run(self, work: impl FnOnce() -> Result<T, String> + 'static) {
    if self.busy.get_untracked() {
      return;
    }
    self.busy.set(true);
    self.done.set(None);
    spawn_local(async move {
      next_paint().await;
      let start = now_ms();
      let result = work();
      let took_ms = now_ms() - start;
      self.done.set(Some(Done { result, took_ms }));
      self.busy.set(false);
    });
  }
}

/// `Took 84 ms`, once the job has succeeded.
#[component]
pub fn Took<T: Clone + Send + Sync + 'static>(job: Job<T>) -> impl IntoView {
  move || {
    let done = job.done.read();
    done.as_ref().filter(|d| d.result.is_ok()).map(|d| {
      view! {
        <span class="text-xs text-muted-foreground tabular-nums">"Took " {format_ms(d.took_ms)}</span>
      }
    })
  }
}

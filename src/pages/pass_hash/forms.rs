//! What every algorithm's panel shares: the parameters card, and the Hash and
//! Verify cards. A panel only supplies its controls and two functions.

use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::components::output::OutputField;
use crate::components::secret_input::SecretInput;
use crate::components::ui::alert::{Alert, AlertVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::card::{Card, CardContent, CardDescription, CardHeader, CardTitle};
use crate::components::ui::field::Field;
use crate::components::ui::icon::{Icon, LuArrowRight};
use crate::components::ui::spinner::Spinner;
use crate::components::ui::textarea::Textarea;
use crate::utils::browser::{format_ms, next_paint, now_ms};

/// A finished computation and how long it took.
#[derive(Clone)]
struct Done<T> {
  result: Result<T, String>,
  took_ms: f64,
}

/// One slow computation at a time, with its latest result.
struct Job<T: Send + Sync + 'static> {
  busy: RwSignal<bool>,
  done: RwSignal<Option<Done<T>>>,
}

impl<T: Send + Sync + 'static> Clone for Job<T> {
  fn clone(&self) -> Self {
    *self
  }
}

impl<T: Send + Sync + 'static> Copy for Job<T> {}

impl<T: Send + Sync + 'static> Job<T> {
  fn new() -> Self {
    Self {
      busy: RwSignal::new(false),
      done: RwSignal::new(None),
    }
  }

  /// Runs `work` on the main thread, after the browser has drawn the spinner.
  fn run(self, work: impl FnOnce() -> Result<T, String> + 'static) {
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

/// Parameters on top, Hash and Verify side by side below.
#[component]
pub fn AlgorithmPanel(
  /// Unique prefix for element ids.
  id: &'static str,
  /// What the algorithm is and how the parameters apply.
  about: &'static str,
  /// Shape of a stored hash, e.g. `$2b$11$…`.
  format: &'static str,
  /// Hash a password. Reads the parameters reactively.
  #[prop(into)]
  hash: Callback<String, Result<String, String>>,
  /// Check a password against a stored hash.
  #[prop(into)]
  verify: Callback<(String, String), Result<bool, String>>,
  /// Signals `verify` depends on: its verdict is dropped when they change.
  #[prop(into, optional)]
  verify_params: Option<Callback<()>>,
  /// The parameter controls.
  children: Children,
) -> impl IntoView {
  let stored = RwSignal::new(String::new());
  view! {
    <div class="space-y-5">
      <Card>
        <CardHeader>
          <CardTitle>"Parameters"</CardTitle>
          <CardDescription class="max-w-3xl text-pretty">{about}</CardDescription>
        </CardHeader>
        <CardContent>{children()}</CardContent>
      </Card>
      <div class="grid items-start gap-5 lg:grid-cols-2">
        <HashCard id format hash on_use=move |h| stored.set(h) />
        <VerifyCard id format stored verify verify_params />
      </div>
    </div>
  }
}

#[component]
fn SubmitButton(
  label: &'static str,
  busy_label: &'static str,
  busy: RwSignal<bool>,
  #[prop(into)] incomplete: Signal<bool>,
) -> impl IntoView {
  view! {
    <Button
      submit=true
      size=ButtonSize::Lg
      class="w-full sm:w-fit"
      disabled=Signal::derive(move || busy.get() || incomplete.get())
    >
      <Show when=move || busy.get() fallback=move || label>
        <Spinner />
        {busy_label}
      </Show>
    </Button>
  }
}

#[component]
fn HashCard(
  id: &'static str,
  format: &'static str,
  hash: Callback<String, Result<String, String>>,
  /// "Verify this": hands the new hash to the Verify card.
  #[prop(into)]
  on_use: Callback<String>,
) -> impl IntoView {
  let password = RwSignal::new(String::new());
  let job = Job::<String>::new();
  let output = Signal::derive(move || {
    let done = job.done.read();
    done
      .as_ref()
      .and_then(|d| d.result.clone().ok())
      .unwrap_or_default()
  });
  let on_submit = move |ev: leptos::ev::SubmitEvent| {
    ev.prevent_default();
    let password = password.get_untracked();
    if !password.is_empty() {
      job.run(move || untrack(|| hash.run(password)));
    }
  };
  let password_id = format!("{id}-hash-password");
  view! {
    <Card>
      <CardHeader>
        <CardTitle>"Hash"</CardTitle>
      </CardHeader>
      <CardContent>
        <form class="space-y-4" on:submit=on_submit>
          <Field label="Password" html_for=password_id.clone()>
            <SecretInput value=password id=password_id />
          </Field>
          <div class="flex flex-wrap items-center gap-3">
            <SubmitButton
              label="Hash password"
              busy_label="Hashing"
              busy=job.busy
              incomplete=Signal::derive(move || password.read().is_empty())
            />
            {move || {
              job
                .done
                .get()
                .filter(|d| d.result.is_ok())
                .map(|d| {
                  view! {
                    <span class="text-xs text-muted-foreground tabular-nums">
                      "Took " {format_ms(d.took_ms)}
                    </span>
                  }
                })
            }}
          </div>
          <OutputField
            label="Hash"
            value=output
            placeholder=format
            actions=move || {
              view! {
                <Show when=move || !output.read().is_empty()>
                  <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Xs
                    class="text-muted-foreground"
                    on:click=move |_| on_use.run(output.get_untracked())
                  >
                    "Verify this"
                    <Icon icon=LuArrowRight />
                  </Button>
                </Show>
              }
            }
          />
          <div aria-live="polite" class="empty:hidden">
            {move || {
              job
                .done
                .get()
                .and_then(|d| d.result.err())
                .map(|e| view! { <Alert variant=AlertVariant::Warning title="Couldn't hash with these parameters" detail=e /> })
            }}
          </div>
        </form>
      </CardContent>
    </Card>
  }
}

#[component]
fn VerifyCard(
  id: &'static str,
  format: &'static str,
  stored: RwSignal<String>,
  verify: Callback<(String, String), Result<bool, String>>,
  verify_params: Option<Callback<()>>,
) -> impl IntoView {
  let password = RwSignal::new(String::new());
  let job = Job::<bool>::new();
  // A verdict never outlives the values it was about.
  Effect::new(move |_| {
    password.track();
    stored.track();
    if let Some(track) = verify_params {
      track.run(());
    }
    job.done.set(None);
  });
  let on_submit = move |ev: leptos::ev::SubmitEvent| {
    ev.prevent_default();
    let (password, hash) = (password.get_untracked(), stored.get_untracked());
    if !password.is_empty() && !hash.trim().is_empty() {
      job.run(move || untrack(|| verify.run((password, hash.trim().to_owned()))));
    }
  };
  let password_id = format!("{id}-verify-password");
  let stored_id = format!("{id}-verify-hash");
  view! {
    <Card>
      <CardHeader>
        <CardTitle>"Verify"</CardTitle>
      </CardHeader>
      <CardContent>
        <form class="space-y-4" on:submit=on_submit>
          <Field label="Password" html_for=password_id.clone()>
            <SecretInput value=password id=password_id />
          </Field>
          <Field label="Stored hash" html_for=stored_id.clone()>
            <Textarea
              value=stored
              class="font-mono text-base md:text-xs/relaxed"
              attr:id=stored_id
              attr:placeholder=format
            />
          </Field>
          <SubmitButton
            label="Verify password"
            busy_label="Verifying"
            busy=job.busy
            incomplete=Signal::derive(move || password.read().is_empty() || stored.read().trim().is_empty())
          />
          <div aria-live="polite" class="empty:hidden">
            {move || {
              job
                .done
                .get()
                .map(|d| match d.result {
                  Ok(true) => {
                    view! { <Alert variant=AlertVariant::Success title="The password matches this hash" /> }
                  }
                  Ok(false) => {
                    view! { <Alert variant=AlertVariant::Destructive title="The password doesn't match this hash" /> }
                  }
                  Err(e) => {
                    view! { <Alert variant=AlertVariant::Warning title="Can't check this hash" detail=e /> }
                  }
                })
            }}
          </div>
        </form>
      </CardContent>
    </Card>
  }
}

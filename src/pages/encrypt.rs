//! `/encrypt`: passphrase encryption. Encrypting offers every [`Scheme`]; decrypting detects it.

use leptos::prelude::*;

use crate::components::app_layout::AppLayout;
use crate::components::job::{Job, Took};
use crate::components::output::OutputField;
use crate::components::secret_input::{SecretInput, provide_hide_secrets};
use crate::components::ui::alert::{Alert, AlertVariant};
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::card::{Card, CardContent, CardHeader, CardTitle};
use crate::components::ui::field::Field;
use crate::components::ui::icon::{Icon, LuLock, LuLockOpen, LuRotateCcw};
use crate::components::ui::input::NumberInput;
use crate::components::ui::segmented::Segmented;
use crate::components::ui::spinner::Spinner;
use crate::components::ui::textarea::Textarea;
use crate::utils::encrypt_argon2::{Cipher, Detected, KdfParams, Scheme, decrypt, detect, encrypt};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
  Encrypt,
  Decrypt,
}

/// The Argon2id settings for new payloads, as the form edits them.
#[derive(Clone, Copy)]
struct KdfSettings {
  memory_mib: RwSignal<u32>,
  passes: RwSignal<u32>,
  lanes: RwSignal<u32>,
}

impl KdfSettings {
  fn new(kdf: KdfParams) -> Self {
    Self {
      memory_mib: RwSignal::new(kdf.memory_kib / 1024),
      passes: RwSignal::new(kdf.passes.into()),
      lanes: RwSignal::new(kdf.lanes.into()),
    }
  }

  fn set(self, kdf: KdfParams) {
    self.memory_mib.set(kdf.memory_kib / 1024);
    self.passes.set(kdf.passes.into());
    self.lanes.set(kdf.lanes.into());
  }

  fn get(self) -> KdfParams {
    // The fields keep these in range. `encrypt` checks them again.
    let small = |n: u32| u8::try_from(n).unwrap_or(u8::MAX);
    KdfParams {
      memory_kib: self.memory_mib.get() * 1024,
      passes: small(self.passes.get()),
      lanes: small(self.lanes.get()),
    }
  }
}

fn default_kdf(scheme: Scheme) -> Option<KdfParams> {
  match scheme {
    Scheme::Argon2(cipher) => Some(cipher.default_kdf()),
    Scheme::Legacy => None,
  }
}

/// How the key is made, e.g. `Argon2id · 32 MiB · 3 passes · 1 lane`.
fn kdf_text(detected: Detected) -> String {
  detected
    .kdf
    .map_or_else(|| "SHA-256 · 1 pass".to_owned(), |kdf| kdf.to_string())
}

/// Badge and trade-offs of a scheme.
fn about(scheme: Scheme) -> (&'static str, BadgeVariant, &'static str) {
  match scheme {
    Scheme::Argon2(Cipher::XChaCha20Poly1305) => (
      "Recommended",
      BadgeVariant::Default,
      "Fast on every device, with a random nonce so long that it never repeats in practice.",
    ),
    Scheme::Argon2(Cipher::Aes256Gcm) => (
      "Standard",
      BadgeVariant::Secondary,
      "The widely used NIST cipher, with an extra key derivation step for every payload.",
    ),
    Scheme::Argon2(Cipher::Aes256GcmSiv) => (
      "Hardened",
      BadgeVariant::Secondary,
      "Stays safe even if a nonce repeats, and each guess costs twice the memory. Slowest, and may fail on devices low on memory.",
    ),
    Scheme::Legacy => (
      "Compatibility",
      BadgeVariant::Destructive,
      "Only for older copies of this tool. Passphrases are fast to guess, so use a long, random one.",
    ),
  }
}

#[component]
fn SchemePicker(value: RwSignal<Scheme>, settings: KdfSettings) -> impl IntoView {
  view! {
    <fieldset class="min-w-0">
      <legend class="mb-2 text-sm leading-none font-medium">"Algorithm"</legend>
      <div class="grid gap-3 sm:grid-cols-2">
        {Scheme::ALL
          .map(|scheme| {
            let (badge, variant, text) = about(scheme);
            // The chosen card follows the fields below; the others show their defaults.
            let kdf = move || {
              default_kdf(scheme)
                .map(|default| if value.get() == scheme { settings.get() } else { default })
            };
            view! {
              <label class="relative flex cursor-pointer flex-col items-start gap-1.5 rounded-md border border-input p-3 transition-colors select-none hover:bg-muted/50 has-checked:border-primary has-checked:bg-primary/5 has-focus-visible:border-ring has-focus-visible:ring-3 has-focus-visible:ring-ring/30">
                <input
                  type="radio"
                  name="encrypt-scheme"
                  class="absolute inset-0 cursor-pointer appearance-none opacity-0"
                  checked=value.get_untracked() == scheme
                  prop:checked=move || value.get() == scheme
                  on:change=move |_| value.set(scheme)
                />
                <Badge variant>{badge}</Badge>
                <span class="text-sm font-medium">{scheme.name()}</span>
                <span class="text-xs/relaxed text-muted-foreground">{text}</span>
                <span class="mt-auto pt-1 text-xs text-muted-foreground tabular-nums">
                  {move || kdf_text(Detected { scheme, kdf: kdf() })}
                </span>
              </label>
            }
          })
          .collect_view()}
      </div>
    </fieldset>
  }
}

/// Memory, passes and lanes of Argon2id. Nothing for the legacy format, which has no settings.
#[component]
fn KdfFields(scheme: RwSignal<Scheme>, settings: KdfSettings) -> impl IntoView {
  let changed = move || default_kdf(scheme.get()).is_some_and(|default| settings.get() != default);
  let (memory, passes, lanes) = (KdfParams::MEMORY_KIB, KdfParams::PASSES, KdfParams::LANES);
  let (min_mib, max_mib) = (memory.start() / 1024, memory.end() / 1024);
  let (min_passes, max_passes) = (u32::from(*passes.start()), u32::from(*passes.end()));
  let (min_lanes, max_lanes) = (u32::from(*lanes.start()), u32::from(*lanes.end()));
  view! {
    <Show when=move || default_kdf(scheme.get()).is_some()>
      <fieldset class="min-w-0">
        <legend class="sr-only">"Argon2id settings"</legend>
        <div class="grid gap-4 sm:grid-cols-3">
          <Field label=format!("Memory (MiB, {min_mib} to {max_mib})") html_for="encrypt-memory">
            <NumberInput value=settings.memory_mib min=min_mib max=max_mib id="encrypt-memory" />
          </Field>
          <Field label=format!("Passes ({min_passes} to {max_passes})") html_for="encrypt-passes">
            <NumberInput value=settings.passes min=min_passes max=max_passes id="encrypt-passes" />
          </Field>
          <Field label=format!("Lanes ({min_lanes} to {max_lanes})") html_for="encrypt-lanes">
            <NumberInput value=settings.lanes min=min_lanes max=max_lanes id="encrypt-lanes" />
          </Field>
        </div>
        <div class="mt-1.5 flex min-h-6 flex-wrap items-center justify-between gap-2">
          <p class="text-xs/relaxed text-muted-foreground">
            "More memory and passes slow down guessing, but also encrypting and decrypting. Saved in the result."
          </p>
          <Show when=changed>
            <Button
              variant=ButtonVariant::Ghost
              size=ButtonSize::Xs
              class="text-muted-foreground"
              on:click=move |_| {
                if let Some(default) = default_kdf(scheme.get_untracked()) {
                  settings.set(default);
                }
              }
            >
              <Icon icon=LuRotateCcw />
              "Reset to defaults"
            </Button>
          </Show>
        </div>
      </fieldset>
    </Show>
  }
}

/// What the pasted payload was encrypted with.
#[component]
fn DetectedScheme(#[prop(into)] payload: Signal<String>) -> impl IntoView {
  let detected = Memo::new(move |_| {
    let payload = payload.read();
    (!payload.trim().is_empty()).then(|| detect(&payload).map_err(|e| e.to_string()))
  });
  view! {
    <div aria-live="polite" class="text-xs/relaxed text-muted-foreground">
      {move || match detected.get() {
        None => view! { "The algorithm is detected from the text." }.into_any(),
        Some(Err(e)) => view! { {e} }.into_any(),
        Some(Ok(found)) => {
          view! {
            <div class="flex flex-wrap items-center gap-x-2 gap-y-1">
              "Detected"
              <Badge variant=BadgeVariant::Secondary>{found.scheme.name()}</Badge>
              <span class="tabular-nums">{kdf_text(found)}</span>
            </div>
          }
            .into_any()
        }
      }}
    </div>
  }
}

#[component]
pub fn EncryptPage() -> impl IntoView {
  provide_hide_secrets();
  let mode = RwSignal::new(Mode::Encrypt);
  let cipher = Cipher::XChaCha20Poly1305;
  let scheme = RwSignal::new(Scheme::Argon2(cipher));
  let settings = KdfSettings::new(cipher.default_kdf());
  let text = RwSignal::new(String::new());
  let passphrase = RwSignal::new(String::new());
  let job = Job::<String>::default();

  // Every algorithm starts from its own defaults.
  Effect::new(move |_| {
    if let Some(default) = default_kdf(scheme.get()) {
      settings.set(default);
    }
  });
  // A result never outlives the input it came from.
  Effect::new(move |_| {
    mode.track();
    scheme.track();
    settings.get();
    text.track();
    passphrase.track();
    job.done.set(None);
  });

  let encrypting = move || mode.get() == Mode::Encrypt;
  // Decrypting with an empty passphrase is allowed: older payloads may have one.
  let incomplete = Signal::derive(move || {
    text.read().is_empty() || (encrypting() && passphrase.read().is_empty())
  });
  let on_submit = move |ev: leptos::ev::SubmitEvent| {
    ev.prevent_default();
    if incomplete.get_untracked() {
      return;
    }
    // Inputs are read when the work starts, so the result always matches what is on screen.
    job.run(move || {
      let (text, key) = (text.read_untracked(), passphrase.read_untracked());
      match mode.get_untracked() {
        Mode::Encrypt => encrypt(
          scheme.get_untracked(),
          Some(untrack(|| settings.get())),
          &text,
          &key,
        ),
        Mode::Decrypt => decrypt(&text, &key),
      }
      .map_err(|e| e.to_string())
    });
  };
  let output = Signal::derive(move || {
    let done = job.done.read();
    done
      .as_ref()
      .and_then(|d| d.result.clone().ok())
      .unwrap_or_default()
  });

  view! {
    <AppLayout
      title="Encrypt & decrypt"
      subtitle="Lock text with a passphrase. Without it the text can't be read, and any change to it is detected."
    >
      <Card class="rise">
        <CardHeader class="flex items-center justify-between gap-3">
          <CardTitle>{move || if encrypting() { "Encrypt text" } else { "Decrypt text" }}</CardTitle>
          <Segmented
            value=mode
            options=&[(Mode::Encrypt, "Encrypt"), (Mode::Decrypt, "Decrypt")]
            name="encrypt-mode"
            label="Direction"
          />
        </CardHeader>
        <CardContent class="space-y-5">
          <Show when=encrypting>
            <SchemePicker value=scheme settings />
            <KdfFields scheme settings />
          </Show>
          <div class="grid gap-x-6 gap-y-5 lg:grid-cols-2">
            <form class="flex min-w-0 flex-col gap-4" on:submit=on_submit>
              <div class="flex flex-col gap-1.5">
                <label for="encrypt-text" class="flex min-h-7 items-center text-sm leading-none font-medium">
                  {move || if encrypting() { "Plain text" } else { "Encrypted text" }}
                </label>
                <Textarea
                  value=text
                  class="min-h-36"
                  attr:id="encrypt-text"
                  attr:placeholder=move || {
                    if encrypting() { "Type or paste text" } else { "Paste text encrypted with this tool" }
                  }
                />
                <Show when=move || !encrypting()>
                  <DetectedScheme payload=text />
                </Show>
              </div>
              <Field
                label="Passphrase"
                html_for="encrypt-key"
                hint="Used exactly as typed, including spaces. It can't be recovered, and a long one is the best protection."
              >
                <SecretInput value=passphrase id="encrypt-key" />
              </Field>
              <div class="flex flex-wrap items-center gap-3">
                <Button
                  submit=true
                  size=ButtonSize::Lg
                  class="w-full sm:w-fit"
                  disabled=Signal::derive(move || job.busy.get() || incomplete.get())
                >
                  {move || {
                    if job.busy.get() {
                      view! { <Spinner /> {if encrypting() { "Encrypting" } else { "Decrypting" }} }.into_any()
                    } else if encrypting() {
                      view! { <Icon icon=LuLock /> "Encrypt" }.into_any()
                    } else {
                      view! { <Icon icon=LuLockOpen /> "Decrypt" }.into_any()
                    }
                  }}
                </Button>
                <Took job />
              </div>
            </form>
            <div class="flex min-w-0 flex-col gap-3">
              <OutputField
                label="Result"
                value=output
                placeholder="The result appears here"
                class="min-h-36 max-h-96"
                actions=move || {
                  view! {
                    <Show when=move || encrypting() && !output.read().is_empty()>
                      <Button
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::Xs
                        class="text-muted-foreground"
                        on:click=move |_| {
                          let payload = output.get_untracked();
                          mode.set(Mode::Decrypt);
                          text.set(payload);
                        }
                      >
                        <Icon icon=LuLockOpen />
                        "Decrypt this"
                      </Button>
                    </Show>
                  }
                }
              />
              <div aria-live="polite">
                {move || {
                  job
                    .done
                    .get()
                    .and_then(|d| d.result.err())
                    .map(|e| {
                      let title = if encrypting() { "Couldn't encrypt" } else { "Couldn't decrypt" };
                      view! { <Alert variant=AlertVariant::Warning title detail=e /> }
                    })
                }}
              </div>
            </div>
          </div>
        </CardContent>
      </Card>
    </AppLayout>
  }
}

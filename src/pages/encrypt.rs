//! `/encrypt`: passphrase encryption with AES-256-GCM.

use leptos::prelude::*;

use crate::components::app_layout::AppLayout;
use crate::components::output::OutputField;
use crate::components::secret_input::{SecretInput, provide_hide_secrets};
use crate::components::ui::alert::{Alert, AlertVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::card::{Card, CardContent, CardHeader, CardTitle};
use crate::components::ui::field::Field;
use crate::components::ui::icon::{Icon, LuLock, LuLockOpen};
use crate::components::ui::segmented::Segmented;
use crate::components::ui::textarea::Textarea;
use crate::utils::encrypt::{decrypt_text, encrypt_text};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
  Encrypt,
  Decrypt,
}

#[component]
pub fn EncryptPage() -> impl IntoView {
  provide_hide_secrets();
  let mode = RwSignal::new(Mode::Encrypt);
  let text = RwSignal::new(String::new());
  let passphrase = RwSignal::new(String::new());
  let result = RwSignal::new(None::<Result<String, String>>);

  // A result never outlives the input it came from.
  Effect::new(move |_| {
    mode.track();
    text.track();
    passphrase.track();
    result.set(None);
  });

  let on_submit = move |ev: leptos::ev::SubmitEvent| {
    ev.prevent_default();
    let (text, key) = (text.get_untracked(), passphrase.get_untracked());
    let output = match mode.get_untracked() {
      Mode::Encrypt => encrypt_text(&text, &key),
      Mode::Decrypt => decrypt_text(text.trim(), &key),
    };
    result.set(Some(output.map_err(|e| e.to_string())));
  };
  let encrypting = move || mode.get() == Mode::Encrypt;
  let output = Signal::derive(move || result.get().and_then(Result::ok).unwrap_or_default());
  // Decrypting with an empty passphrase is allowed: older payloads may have one.
  let incomplete = Signal::derive(move || {
    text.read().is_empty() || (encrypting() && passphrase.read().is_empty())
  });

  view! {
    <AppLayout
      title="Encrypt & decrypt"
      subtitle="Lock text with a passphrase. Without it the text can't be read, and any change to it is detected."
    >
      <Card class="rise">
        <CardHeader class="flex items-center justify-between gap-3">
          <CardTitle>"AES-256-GCM"</CardTitle>
          <Segmented
            value=mode
            options=&[(Mode::Encrypt, "Encrypt"), (Mode::Decrypt, "Decrypt")]
            name="encrypt-mode"
            label="Direction"
          />
        </CardHeader>
        <CardContent>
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
              </div>
              <Field
                label="Passphrase"
                html_for="encrypt-key"
                hint="The key is one SHA-256 of the passphrase, which is fast to guess against. Use a long, random one."
              >
                <SecretInput value=passphrase id="encrypt-key" />
              </Field>
              <Button submit=true size=ButtonSize::Lg class="w-full sm:w-fit" disabled=incomplete>
                <Show when=encrypting fallback=|| view! { <Icon icon=LuLockOpen /> "Decrypt" }>
                  <Icon icon=LuLock />
                  "Encrypt"
                </Show>
              </Button>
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
                  result
                    .get()
                    .and_then(Result::err)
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

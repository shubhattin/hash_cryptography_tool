//! `/`: digests and Base64 (both update as you type), and random values.

use leptos::prelude::*;

use crate::components::app_layout::AppLayout;
use crate::components::copy_button::CopyButton;
use crate::components::output::{OutputBox, OutputField};
use crate::components::ui::alert::{Alert, AlertVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::card::{Card, CardContent, CardDescription, CardHeader, CardTitle};
use crate::components::ui::field::Field;
use crate::components::ui::icon::{Icon, LuArrowDownUp, LuRefreshCw, LuX};
use crate::components::ui::input::NumberInput;
use crate::components::ui::segmented::Segmented;
use crate::components::ui::textarea::Textarea;
use crate::components::ui::tooltip::Tooltip;
use crate::utils::codec::{
  decode_base64, encode_base64, generate_alphanumeric, generate_uuid_v4, generate_uuid_v6,
};
use crate::utils::hash::{DigestAlgorithm, generate_salt_hex, hash_text};

#[component]
pub fn HashesPage() -> impl IntoView {
  view! {
    <AppLayout
      title="Hashes & encoding"
      subtitle="SHA-2 and SHA-3 digests, Base64, and random salts, UUIDs and codes."
    >
      <div class="space-y-5">
        <DigestCard />
        <div class="grid items-start gap-5 lg:grid-cols-2">
          <Base64Card />
          <RandomCard />
        </div>
      </div>
    </AppLayout>
  }
}

/// Empties a text field; only there while it has content.
#[component]
fn ClearButton(value: RwSignal<String>) -> impl IntoView {
  view! {
    <Show when=move || !value.read().is_empty()>
      <Button
        variant=ButtonVariant::Ghost
        size=ButtonSize::Xs
        class="-mr-2 text-muted-foreground"
        on:click=move |_| value.set(String::new())
      >
        <Icon icon=LuX />
        "Clear"
      </Button>
    </Show>
  }
}

#[component]
fn DigestCard() -> impl IntoView {
  let text = RwSignal::new(String::new());
  view! {
    <Card class="rise">
      <CardHeader>
        <CardTitle>"Digest"</CardTitle>
        <CardDescription>"Hashes the UTF-8 bytes of your text, as you type."</CardDescription>
      </CardHeader>
      <CardContent class="space-y-5">
        <Field label="Text" html_for="digest-text" action=move || view! { <ClearButton value=text /> }>
          <Textarea value=text class="min-h-20" attr:id="digest-text" attr:placeholder="Type or paste text" />
        </Field>
        <div class="divide-y border-t">
          {DigestAlgorithm::ALL
            .into_iter()
            .map(|algorithm| view! { <DigestRow algorithm text /> })
            .collect_view()}
        </div>
      </CardContent>
    </Card>
  }
}

#[component]
fn DigestRow(algorithm: DigestAlgorithm, text: RwSignal<String>) -> impl IntoView {
  let digest = Memo::new(move |_| {
    let text = text.read();
    if text.is_empty() {
      String::new()
    } else {
      hash_text(&text, algorithm)
    }
  });
  view! {
    <div class="py-3 last:pb-0">
      <div class="flex h-7 items-center justify-between gap-2">
        <span class="text-sm font-medium">{algorithm.name()}</span>
        <CopyButton text=digest label=format!("Copy {}", algorithm.name()) />
      </div>
      // One line for a 512-bit digest from `lg` up; the height is reserved so
      // the page doesn't jump on the first keystroke.
      <output
        for="digest-text"
        class="mt-0.5 block min-h-5 font-mono text-xs/5 text-foreground wrap-anywhere select-all lg:text-[11.5px]/5"
      >
        {move || digest.get()}
      </output>
      <Fingerprint digest bytes=algorithm.hex_length() / 2 />
    </div>
  }
}

/// The digest as a strip of cells, one per byte, darker for larger values: a
/// one-letter change in the text visibly redraws the whole strip.
#[component]
fn Fingerprint(digest: Memo<String>, bytes: usize) -> impl IntoView {
  let cell = move |i: usize| {
    let digest = digest.read();
    let byte = digest
      .get(i * 2..i * 2 + 2)
      .and_then(|hex| u8::from_str_radix(hex, 16).ok());
    byte.map_or("0".to_owned(), |b| {
      format!("{:.2}", 0.08 + 0.92 * f64::from(b) / 255.0)
    })
  };
  view! {
    <div aria-hidden="true" class="mt-2 flex h-2 overflow-hidden rounded-full bg-muted">
      {(0..bytes)
        .map(|i| {
          view! {
            <span class="flex-1 bg-primary transition-opacity duration-200" style:opacity=move || cell(i)></span>
          }
        })
        .collect_view()}
    </div>
  }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Base64Mode {
  Encode,
  Decode,
}

#[component]
fn Base64Card() -> impl IntoView {
  let mode = RwSignal::new(Base64Mode::Encode);
  let text = RwSignal::new(String::new());
  let result = Memo::new(move |_| {
    let text = text.read();
    match mode.get() {
      Base64Mode::Encode => Ok(encode_base64(&text)),
      Base64Mode::Decode => decode_base64(&text).map_err(|e| e.to_string()),
    }
  });
  let output = Memo::new(move |_| result.get().unwrap_or_default());
  // Feed the result back in, the other way round.
  let swap = move |_| {
    let next = output.get_untracked();
    mode.update(|m| {
      *m = match m {
        Base64Mode::Encode => Base64Mode::Decode,
        Base64Mode::Decode => Base64Mode::Encode,
      }
    });
    text.set(next);
  };
  view! {
    <Card class="rise [animation-delay:60ms]">
      <CardHeader class="flex items-center justify-between gap-3">
        <CardTitle>"Base64"</CardTitle>
        <Segmented
          value=mode
          options=&[(Base64Mode::Encode, "Encode"), (Base64Mode::Decode, "Decode")]
          name="base64-mode"
          label="Base64 direction"
        />
      </CardHeader>
      <CardContent class="space-y-4">
        <Field label="Input" html_for="base64-text" action=move || view! { <ClearButton value=text /> }>
          <Textarea value=text class="min-h-20" attr:id="base64-text" attr:placeholder="Type or paste text" />
        </Field>
        <OutputField
          label="Result"
          value=output
          placeholder="Updates as you type"
          class="max-h-60"
          actions=move || {
            view! {
              <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::Xs
                class="text-muted-foreground"
                disabled=Signal::derive(move || output.read().is_empty())
                on:click=swap
              >
                <Icon icon=LuArrowDownUp />
                "Use as input"
              </Button>
            }
          }
        />
        {move || {
          result
            .get()
            .err()
            .map(|e| view! { <Alert variant=AlertVariant::Warning title="Can't decode this" detail=e /> })
        }}
      </CardContent>
    </Card>
  }
}

#[component]
fn RandomCard() -> impl IntoView {
  let length = RwSignal::new(32u32);
  view! {
    <Card class="rise [animation-delay:120ms]">
      <CardHeader>
        <CardTitle>"Random values"</CardTitle>
        <CardDescription>"From the browser's cryptographic random generator."</CardDescription>
      </CardHeader>
      <CardContent class="divide-y">
        <RandomRow name="UUID v4" hint="fully random" generate=|| generate_uuid_v4() />
        <RandomRow name="UUID v6" hint="sorts by creation time" generate=|| generate_uuid_v6() />
        <RandomRow name="Salt" hint="16 bytes, hex" generate=|| generate_salt_hex() />
        <RandomRow
          name="Code"
          hint="A–z, 0–9"
          generate=move || generate_alphanumeric(length.get() as usize)
          controls=move || {
            view! {
              <label class="flex items-center gap-2 text-xs text-muted-foreground">
                "Length"
                <NumberInput value=length min=1 max=512 id="code-length" class="h-7 w-18" />
              </label>
            }
          }
        />
      </CardContent>
    </Card>
  }
}

/// One generated value, made on load and again on refresh (or whenever a
/// signal `generate` reads changes).
#[component]
fn RandomRow(
  name: &'static str,
  hint: &'static str,
  #[prop(into)] generate: Callback<(), String>,
  #[prop(into, optional)] controls: ViewFn,
) -> impl IntoView {
  let value = RwSignal::new(String::new());
  // In an effect, so nothing random is baked into the static HTML.
  Effect::new(move |_| value.set(generate.run(())));
  view! {
    <div class="py-3 first:pt-0 last:pb-0">
      <div class="flex min-h-7 items-center justify-between gap-2">
        <p class="text-sm">
          <span class="font-medium">{name}</span>
          <span class="ml-2 text-xs text-muted-foreground">{hint}</span>
        </p>
        <div class="flex items-center gap-1">
          {controls.run()} <Tooltip content="New value">
            <Button
              variant=ButtonVariant::Ghost
              size=ButtonSize::IconSm
              attr:aria-label=format!("New {name}")
              on:click=move |_| value.set(untrack(|| generate.run(())))
            >
              <Icon icon=LuRefreshCw />
            </Button>
          </Tooltip> <CopyButton text=value label=format!("Copy {name}") />
        </div>
      </div>
      <OutputBox value placeholder="…" class="mt-1 max-h-40" />
    </div>
  }
}

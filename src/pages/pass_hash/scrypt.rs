use leptos::prelude::*;

use super::forms::AlgorithmPanel;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::field::Field;
use crate::components::ui::input::NumberInput;
use crate::components::ui::native_select::NativeSelect;
use crate::components::ui::switch::Switch;
use crate::utils::pass_hash::{
  ScryptConfig, better_auth_scrypt_hash, better_auth_scrypt_verify, scrypt_hash, scrypt_verify,
};

/// N from 2^2 to 2^16.
fn cost_options() -> Vec<(u32, String)> {
  (2..=16)
    .map(|log_n| (1 << log_n, format!("{} (2^{log_n})", 1u32 << log_n)))
    .collect()
}

#[component]
pub fn ScryptPanel() -> impl IntoView {
  let better_auth = RwSignal::new(false);
  let cost = RwSignal::new(8u32);
  let block_size = RwSignal::new(8u32);
  let parallelism = RwSignal::new(1u32);
  let length = RwSignal::new(64u32);
  let config = move || ScryptConfig {
    cost_factor: cost.get(),
    block_size: block_size.get(),
    parallelism: parallelism.get(),
    hash_length: length.get() as usize,
  };
  view! {
    <AlgorithmPanel
      id="scrypt"
      about="Memory-hard. This format doesn't store its parameters, so they apply to both hashing and verifying."
      format="salt_hex:hash_hex"
      hash=move |password: String| {
        if better_auth.get() {
          better_auth_scrypt_hash(&password)
        } else {
          scrypt_hash(&password, config())
        }
          .map_err(|e| e.to_string())
      }
      verify=move |(password, hash): (String, String)| {
        if better_auth.get() {
          better_auth_scrypt_verify(&password, &hash)
        } else {
          scrypt_verify(&password, &hash, config())
        }
          .map_err(|e| e.to_string())
      }
      verify_params=move |()| {
        better_auth.track();
        config();
      }
    >
      <div class="space-y-4">
        <div class="flex items-center gap-3">
          <Switch
            checked=better_auth
            on_change=move |on| better_auth.set(on)
            aria_label=Signal::stored("Better Auth preset".to_owned())
          />
          <span class="text-sm font-medium">"Better Auth preset"</span>
        </div>
        <Show
          when=move || !better_auth.get()
          fallback=|| {
            view! {
              <div class="flex flex-wrap gap-1.5 font-mono">
                {["N=16384", "r=16", "p=1", "64 bytes", "NFKC password", "salt as hex text"]
                  .map(|p| view! { <Badge variant=BadgeVariant::Secondary>{p}</Badge> })
                  .collect_view()}
              </div>
            }
          }
        >
          <div class="grid grid-cols-2 gap-4 lg:grid-cols-4">
            <Field label="Cost (N)" html_for="scrypt-cost">
              <NativeSelect value=cost options=cost_options() id="scrypt-cost" />
            </Field>
            <Field label="Block size (r)" html_for="scrypt-block">
              <NumberInput value=block_size min=1 max=32 id="scrypt-block" />
            </Field>
            <Field label="Parallelism (p)" html_for="scrypt-parallelism">
              <NumberInput value=parallelism min=1 max=16 id="scrypt-parallelism" />
            </Field>
            <Field label="Length (bytes)" html_for="scrypt-length">
              <NumberInput value=length min=8 max=512 id="scrypt-length" />
            </Field>
          </div>
        </Show>
      </div>
    </AlgorithmPanel>
  }
}

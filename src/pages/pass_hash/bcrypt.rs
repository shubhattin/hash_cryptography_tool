use leptos::prelude::*;

use super::forms::AlgorithmPanel;
use crate::components::ui::field::Field;
use crate::components::ui::slider::Slider;
use crate::utils::pass_hash::{bcrypt_hash, bcrypt_verify};

#[component]
pub fn BcryptPanel() -> impl IntoView {
  let cost = RwSignal::new(11u32);
  view! {
    <AlgorithmPanel
      id="bcrypt"
      about="Uses only the first 72 bytes of a password. The cost is stored in the hash, so verifying reads it from there."
      format="$2b$11$…"
      hash=move |password: String| bcrypt_hash(&password, cost.get()).map_err(|e| e.to_string())
      verify=|(password, hash): (String, String)| bcrypt_verify(&password, &hash).map_err(|e| e.to_string())
    >
      <Field
        label="Cost"
        html_for="bcrypt-cost"
        hint="Each step doubles the time. Above 14 the page freezes for several seconds or more while it works."
        class="max-w-md"
        action=move || view! { <span class="font-mono text-sm tabular-nums">{move || cost.get()}</span> }
      >
        <Slider value=cost min=6 max=20 id="bcrypt-cost" />
      </Field>
    </AlgorithmPanel>
  }
}

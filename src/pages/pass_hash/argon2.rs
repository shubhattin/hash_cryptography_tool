use leptos::prelude::*;

use super::forms::AlgorithmPanel;
use crate::components::ui::field::Field;
use crate::components::ui::input::NumberInput;
use crate::components::ui::segmented::Segmented;
use crate::utils::pass_hash::{ArgonVariant, argon2_hash, argon2_verify};

#[component]
pub fn Argon2Panel() -> impl IntoView {
  let variant = RwSignal::new(ArgonVariant::Id);
  let memory = RwSignal::new(512u32);
  let iterations = RwSignal::new(128u32);
  let parallelism = RwSignal::new(2u32);
  let length = RwSignal::new(32u32);
  view! {
    <AlgorithmPanel
      id="argon2"
      about="Memory-hard, and the usual choice for new systems. The parameters are stored in the hash, so verifying reads them from there."
      format="$argon2id$v=19$m=512,t=128,p=2$…"
      hash=move |password: String| {
        argon2_hash(&password, variant.get(), parallelism.get(), iterations.get(), memory.get(), length.get())
          .map_err(|e| e.to_string())
      }
      verify=|(password, hash): (String, String)| argon2_verify(&password, &hash).map_err(|e| e.to_string())
    >
      <div class="space-y-4">
        <Segmented
          value=variant
          options=&[
            (ArgonVariant::Id, "Argon2id"),
            (ArgonVariant::I, "Argon2i"),
            (ArgonVariant::D, "Argon2d"),
          ]
          name="argon2-variant"
          label="Variant"
        />
        <div class="grid grid-cols-2 gap-4 lg:grid-cols-4">
          <Field label="Memory (KiB)" html_for="argon2-memory">
            <NumberInput value=memory min=8 max=1_048_576 id="argon2-memory" />
          </Field>
          <Field label="Iterations" html_for="argon2-iterations">
            <NumberInput value=iterations min=1 max=65_536 id="argon2-iterations" />
          </Field>
          <Field label="Parallelism" html_for="argon2-parallelism">
            <NumberInput value=parallelism min=1 max=16 id="argon2-parallelism" />
          </Field>
          <Field label="Length (bytes)" html_for="argon2-length">
            <NumberInput value=length min=16 max=64 id="argon2-length" />
          </Field>
        </div>
      </div>
    </AlgorithmPanel>
  }
}

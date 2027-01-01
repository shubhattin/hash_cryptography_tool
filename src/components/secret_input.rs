//! Password / passphrase field. The eye button shows or hides every secret on
//! the page at once (handy when sharing a screen).

use leptos::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::icon::{Icon, LuEye, LuEyeOff};
use crate::components::ui::input::Input;

#[derive(Clone, Copy)]
struct HideSecrets(RwSignal<bool>);

/// Call once in every page that renders a [`SecretInput`].
pub fn provide_hide_secrets() {
  provide_context(HideSecrets(RwSignal::new(false)));
}

#[component]
pub fn SecretInput(
  value: RwSignal<String>,
  #[prop(into)] id: String,
  #[prop(into, optional)] placeholder: String,
) -> impl IntoView {
  let HideSecrets(hidden) = expect_context();
  // Password managers shouldn't offer to fill or save these.
  view! {
    <div class="relative">
      <Input
        value
        class="pr-9"
        attr:id=id
        attr:placeholder=placeholder
        attr:r#type=move || if hidden.get() { "password" } else { "text" }
        attr:autocomplete="off"
        attr:autocapitalize="off"
        attr:spellcheck="false"
        attr:data-1p-ignore="true"
        attr:data-lpignore="true"
      />
      <Button
        variant=ButtonVariant::Ghost
        size=ButtonSize::IconXs
        class="absolute top-1/2 right-1 -translate-y-1/2 text-muted-foreground active:not-aria-[haspopup]:-translate-y-1/2"
        attr:aria-label="Hide secrets on this page"
        attr:aria-pressed=move || hidden.get().to_string()
        on:click=move |_| hidden.update(|h| *h = !*h)
      >
        <Show when=move || hidden.get() fallback=|| view! { <Icon icon=LuEye /> }>
          <Icon icon=LuEyeOff />
        </Show>
      </Button>
    </div>
  }
}

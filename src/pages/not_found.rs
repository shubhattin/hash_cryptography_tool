//! 404 page: the router's fallback, also rendered to `404.html`, which GitHub
//! Pages serves for unknown paths.

use leptos::prelude::*;
use leptos_meta::Title;

use crate::components::ui::button::{ButtonLink, ButtonVariant};

#[component]
pub fn NotFound() -> impl IntoView {
  view! {
    <Title text="Page not found" />
    <main class="grid min-h-svh place-items-center p-6 text-center">
      <div class="max-w-md">
        <p class="font-mono text-7xl leading-none font-bold tracking-tighter text-primary">"404"</p>
        <h1 class="mt-4 text-lg font-semibold">"This page doesn't exist"</h1>
        <p class="mt-2 text-sm text-muted-foreground">"Check the address, or start from the tools."</p>
        <ButtonLink href="/" variant=ButtonVariant::Outline class="mt-6">
          "Open Hash Tool"
        </ButtonLink>
      </div>
    </main>
  }
}

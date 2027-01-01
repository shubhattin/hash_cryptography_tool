//! Copy-to-clipboard icon button with a "Copied!" tooltip.

use std::time::Duration;

use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::icon::{Icon, LuCheck, LuCopy};
use crate::components::ui::tooltip::Tooltip;
use crate::utils::browser::copy_to_clipboard;

#[derive(Clone, Copy, PartialEq)]
enum CopyState {
  Idle,
  Copied,
  Failed,
}

#[component]
pub fn CopyButton(
  #[prop(into)] text: Signal<String>,
  /// What gets copied, e.g. "Copy SHA-256".
  #[prop(into)]
  label: String,
) -> impl IntoView {
  let state = RwSignal::new(CopyState::Idle);
  let copy = move |_| {
    let text = text.get_untracked();
    spawn_local(async move {
      let ok = copy_to_clipboard(&text).await;
      state.set(if ok {
        CopyState::Copied
      } else {
        CopyState::Failed
      });
      set_timeout(
        move || state.set(CopyState::Idle),
        Duration::from_millis(1500),
      );
    });
  };
  let tooltip = move || match state.get() {
    CopyState::Idle => "Copy",
    CopyState::Copied => "Copied!",
    CopyState::Failed => "Copying was blocked",
  };
  view! {
    <Tooltip content=Signal::derive(move || tooltip().to_owned())>
      <Button
        variant=ButtonVariant::Ghost
        size=ButtonSize::IconSm
        attr:aria-label=label
        disabled=Signal::derive(move || text.read().is_empty())
        on:click=copy
      >
        <Show when=move || state.get() == CopyState::Copied fallback=|| view! { <Icon icon=LuCopy /> }>
          <Icon icon=LuCheck class="text-success" />
        </Show>
      </Button>
    </Tooltip>
  }
}

//! Tabs (rust-ui `tabs`, made controlled; shadcn classes). Panels stay mounted,
//! so what you typed in one tab is still there when you come back.

use leptos::prelude::*;

use super::cn;

/// A tab's value: its `key` ties the tab to its panel through element ids.
pub trait TabKey: Copy + PartialEq + Send + Sync + 'static {
  fn key(self) -> &'static str;
}

#[component]
pub fn TabsList<T: TabKey>(
  value: RwSignal<T>,
  tabs: &'static [(T, &'static str)],
  /// Accessible name of the tab list.
  label: &'static str,
  #[prop(into, optional)] class: String,
) -> impl IntoView {
  let on_keydown = move |ev: leptos::ev::KeyboardEvent| {
    let last = tabs.len() - 1;
    let current = tabs
      .iter()
      .position(|(t, _)| *t == value.get_untracked())
      .unwrap_or(0);
    let next = match ev.key().as_str() {
      "ArrowRight" => (current + 1) % tabs.len(),
      "ArrowLeft" => current.checked_sub(1).unwrap_or(last),
      "Home" => 0,
      "End" => last,
      _ => return,
    };
    ev.prevent_default();
    let tab = tabs[next].0;
    value.set(tab);
    crate::utils::browser::focus_id(&format!("tab-{}", tab.key()));
  };
  view! {
    <div
      role="tablist"
      aria-label=label
      data-slot="tabs-list"
      class=cn("flex h-9 w-full items-center rounded-lg bg-muted p-0.75 text-muted-foreground", &class)
      on:keydown=on_keydown
    >
      {tabs
        .iter()
        .map(|&(tab, text)| {
          let active = move || value.get() == tab;
          view! {
            <button
              type="button"
              role="tab"
              id=format!("tab-{}", tab.key())
              aria-controls=format!("panel-{}", tab.key())
              aria-selected=move || active().to_string()
              tabindex=move || if active() { "0" } else { "-1" }
              data-state=move || if active() { "active" } else { "inactive" }
              class="inline-flex h-full flex-1 cursor-pointer items-center justify-center rounded-md border border-transparent px-2 text-sm font-medium whitespace-nowrap transition-colors outline-none hover:text-foreground focus-visible:border-ring focus-visible:ring-3 focus-visible:ring-ring/30 data-active:bg-background data-active:text-foreground data-active:shadow-sm sm:px-4 dark:data-active:bg-secondary"
              on:click=move |_| value.set(tab)
            >
              {text}
            </button>
          }
        })
        .collect_view()}
    </div>
  }
}

#[component]
pub fn TabsContent<T: TabKey>(
  value: RwSignal<T>,
  tab: T,
  #[prop(into, optional)] class: String,
  children: Children,
) -> impl IntoView {
  view! {
    <div
      role="tabpanel"
      id=format!("panel-{}", tab.key())
      aria-labelledby=format!("tab-{}", tab.key())
      data-slot="tabs-content"
      hidden=move || value.get() != tab
      class=class
    >
      {children()}
    </div>
  }
}

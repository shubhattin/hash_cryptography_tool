//! Dropdown menu (rust-ui `dropdown_menu`, made controlled; shadcn classes).
//!
//! The panel sits under its trigger inside a `relative` wrapper. Opening moves
//! focus to the first item, arrow keys walk the items, and Escape, an outside
//! click or tabbing away closes it.

use leptos::context::Provider;
use leptos::html;
use leptos::prelude::*;

use super::button::{Button, ButtonSize, ButtonVariant};
use super::cn;

#[derive(Clone, Copy)]
struct MenuCtx {
  open: RwSignal<bool>,
}

#[component]
pub fn DropdownMenu(
  /// Accessible name of the (icon-only) trigger button.
  #[prop(into)]
  label: String,
  /// The trigger button's content.
  #[prop(into)]
  trigger: ViewFn,
  #[prop(into, optional)] class: String,
  children: ChildrenFn,
) -> impl IntoView {
  let open = RwSignal::new(false);
  let root = NodeRef::<html::Div>::new();
  let panel = NodeRef::<html::Div>::new();

  #[cfg(feature = "hydrate")]
  {
    use leptos::wasm_bindgen::JsCast;

    let inside = move |target: Option<web_sys::EventTarget>| {
      let node = target.and_then(|t| t.dyn_into::<web_sys::Node>().ok());
      root
        .get_untracked()
        .is_some_and(|root| root.contains(node.as_ref()))
    };
    // `focusin` covers tabbing out of the menu.
    let pointer = window_event_listener(leptos::ev::pointerdown, move |ev| {
      if open.get_untracked() && !inside(ev.target()) {
        open.set(false);
      }
    });
    let focus = window_event_listener(leptos::ev::focusin, move |ev| {
      if open.get_untracked() && !inside(ev.target()) {
        open.set(false);
      }
    });
    on_cleanup(move || {
      pointer.remove();
      focus.remove();
    });
    // Runs once the panel is in the DOM.
    Effect::new(move |_| {
      if let Some(panel) = panel.get() {
        focus_item(&panel, 0);
      }
    });
  }

  let on_keydown = move |ev: leptos::ev::KeyboardEvent| {
    if !open.get_untracked() {
      return;
    }
    #[cfg(feature = "hydrate")]
    {
      let Some(panel) = panel.get_untracked() else {
        return;
      };
      match ev.key().as_str() {
        "Escape" => {
          open.set(false);
          if let Some(root) = root.get_untracked()
            && let Ok(Some(button)) = root.query_selector("button")
          {
            crate::utils::browser::focus(&button);
          }
        }
        "ArrowDown" => focus_item(&panel, 1),
        "ArrowUp" => focus_item(&panel, -1),
        _ => return,
      }
      ev.prevent_default();
    }
    #[cfg(not(feature = "hydrate"))]
    let _ = ev;
  };

  let class = StoredValue::new(cn(
    "absolute top-full right-0 z-50 mt-1.5 min-w-36 origin-top-right rounded-md bg-popover p-1 text-popover-foreground shadow-lg ring-1 ring-foreground/5 duration-100 animate-in fade-in-0 zoom-in-95 slide-in-from-top-2 dark:ring-foreground/10",
    &class,
  ));
  let children = StoredValue::new(children);
  view! {
    <div node_ref=root class="relative inline-flex" on:keydown=on_keydown>
      <Button
        variant=ButtonVariant::Ghost
        size=ButtonSize::Icon
        attr:aria-label=label
        attr:aria-haspopup="menu"
        attr:aria-expanded=move || open.get().to_string()
        on:click=move |_| open.update(|o| *o = !*o)
      >
        {trigger.run()}
      </Button>
      <Show when=move || open.get()>
        <div node_ref=panel role="menu" data-slot="dropdown-menu" class=class.get_value()>
          <Provider value=MenuCtx { open }>{children.read_value()()}</Provider>
        </div>
      </Show>
    </div>
  }
}

/// Focus the menu item `step` away from the focused one (wraps around), or the
/// first one when focus is elsewhere.
#[cfg(feature = "hydrate")]
fn focus_item(panel: &web_sys::HtmlDivElement, step: i32) {
  use leptos::wasm_bindgen::JsCast;
  let Ok(items) = panel.query_selector_all("button") else {
    return;
  };
  let count = items.length() as i32;
  if count == 0 {
    return;
  }
  let active = document().active_element();
  let current = (0..count).find(|&i| {
    let item = items.item(i as u32).and_then(|n| n.dyn_into().ok());
    item.is_some() && item == active
  });
  let next = current.map_or(0, |i| (i + step).rem_euclid(count));
  if let Some(item) = items
    .item(next as u32)
    .and_then(|n| n.dyn_into::<web_sys::Element>().ok())
  {
    crate::utils::browser::focus(&item);
  }
}

/// A radio-style item: `selected` shows the check mark.
#[component]
pub fn DropdownMenuRadioItem(
  #[prop(into)] selected: Signal<bool>,
  #[prop(into)] on_select: Callback<()>,
  children: Children,
) -> impl IntoView {
  use super::icon::{Icon, LuCheck};
  let ctx = expect_context::<MenuCtx>();
  view! {
    <button
      type="button"
      role="menuitemradio"
      aria-checked=move || selected.get().to_string()
      class="relative flex min-h-8 w-full cursor-pointer items-center gap-2 rounded-sm py-1.5 pr-8 pl-2 text-left text-sm outline-hidden select-none hover:bg-foreground/10 focus-visible:bg-foreground/10 [&_svg]:size-4 [&_svg]:shrink-0"
      on:click=move |_| {
        on_select.run(());
        ctx.open.set(false);
      }
    >
      {children()}
      <Show when=move || selected.get()>
        <span class="absolute right-2">
          <Icon icon=LuCheck />
        </span>
      </Show>
    </button>
  }
}

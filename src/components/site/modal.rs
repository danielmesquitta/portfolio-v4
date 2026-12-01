//! Overlays on the native `<dialog>` element.
//!
//! One shared signal says which overlay is open, so only one opens at a time,
//! and any control can open any overlay. `showModal()` gives the browser's own
//! focus trap, `Esc` key, and dark layer.

use leptos::ev;
use leptos::html;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys;
use tw_merge::tw_merge;

/// The overlays of the site.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Overlay {
    QuickMenu,
    Terminal,
    AskAi,
    PhoneMenu,
}

/// Which overlay is open. Provided once per page by `SiteChrome`.
#[derive(Clone, Copy, Debug)]
pub(crate) struct OpenOverlay(pub(crate) RwSignal<Option<Overlay>>);

impl OpenOverlay {
    pub(crate) fn open(self, overlay: Overlay) {
        self.0.set(Some(overlay));
    }

    pub(crate) fn close(self) {
        self.0.set(None);
    }

    pub(crate) fn is_open(self, overlay: Overlay) -> bool {
        self.0.get() == Some(overlay)
    }
}

/// Reads the shared overlay state.
pub(crate) fn use_overlay() -> OpenOverlay {
    expect_context::<OpenOverlay>()
}

/// A modal dialog for one overlay.
///
/// A click on the dark layer closes it. Its content must fill the dialog box,
/// so that a click inside never lands on the `<dialog>` element itself.
///
/// `offset` moves the dialog away from the center, in pixels (x, y). It uses
/// the `transform` property, which has no transition, so the dialog follows
/// the signal at once. The open and close animations use `scale` and
/// `translate`, which are separate properties.
#[component]
pub(crate) fn Modal(
    overlay: Overlay,
    #[prop(into)] label: Signal<String>,
    #[prop(optional, into)] class: String,
    #[prop(optional, into)] offset: Option<Signal<(f64, f64)>>,
    children: Children,
) -> impl IntoView {
    let state = use_overlay();
    let dialog = NodeRef::<html::Dialog>::new();
    let transform = move || {
        offset.map(|offset| {
            let (x, y) = offset.get();
            format!("translate({x}px, {y}px)")
        })
    };

    Effect::new(move |_| {
        let open = state.is_open(overlay);
        let Some(element) = dialog.get() else { return };
        if open && !element.open() {
            // Fails only when the dialog is not in the document.
            let _ = element.show_modal();
        } else if !open && element.open() {
            element.close();
        }
    });

    // The browser closes the dialog on `Esc`. Keep the signal in step, unless
    // another overlay has already taken its place.
    let on_close = move |_: ev::Event| {
        if state.0.get_untracked() == Some(overlay) {
            state.close();
        }
    };

    let on_click = move |event: ev::MouseEvent| {
        let on_backdrop = event
            .target()
            .and_then(|target| target.dyn_into::<web_sys::HtmlDialogElement>().ok())
            .is_some();
        if on_backdrop {
            state.close();
        }
    };

    view! {
        <dialog
            node_ref=dialog
            aria-label=label
            class=tw_merge!(
                "overlay m-auto max-h-none max-w-none bg-transparent p-0 text-foreground backdrop:bg-black/70",
                class
            )
            style:transform=transform
            on:close=on_close
            on:click=on_click
        >
            {children()}
        </dialog>
    }
}

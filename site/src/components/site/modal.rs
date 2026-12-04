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
/// `offset` moves the dialog away from the center, in pixels (x, y). The
/// browser centers the dialog between its `left` and the right edge of the
/// viewport, so a `left` of twice the offset moves the center by the offset.
/// `top` works the same way.
///
/// The offset is not a `transform`. A window with an odd width has its center
/// on half a pixel, and so has its offset. The layout adds the two halves to
/// a whole pixel, but a transform is applied after the browser has rounded
/// the box, so the dialog would be drawn between two pixels.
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
    let left = move || offset.map(|offset| format!("{}px", 2.0 * offset.get().0));
    let top = move || offset.map(|offset| format!("{}px", 2.0 * offset.get().1));

    Effect::new(move |_| {
        let open = state.is_open(overlay);
        let Some(element) = dialog.get() else { return };
        if open && !element.open() {
            if element.is_connected() {
                // Fails only when the dialog is not in the document.
                let _ = element.show_modal();
            } else {
                // The overlays load after the page (`lazy_overlays` in
                // src/overlays/mod.rs). A visitor can ask for one before
                // that, and then this effect runs before the new dialog is
                // in the document. One frame later it is.
                request_animation_frame(move || {
                    let _ = element.show_modal();
                });
            }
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
            style:left=left
            style:top=top
            on:close=on_close
            on:click=on_click
        >
            {children()}
        </dialog>
    }
}

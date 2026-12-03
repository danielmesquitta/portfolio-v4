//! A number that counts up once when it scrolls into view.

use leptos::html;
use leptos::prelude::*;
use leptos_use::{
    UseRafFnOptions, use_element_visibility, use_media_query, use_raf_fn_with_options,
    utils::Pausable,
};

use crate::logic::count_up::number_text::NumberText;

/// How long one count takes.
const DURATION_MS: f64 = 1_200.0;

/// Shows `value`. The first time it scrolls into view it counts from zero up
/// to the value, unless the reader asked for reduced motion.
///
/// The server renders the final value, so readers without JavaScript and search
/// engines always see the real number.
#[component]
pub(crate) fn CountUp(#[prop(into)] value: Signal<String>) -> impl IntoView {
    let node = NodeRef::<html::Span>::new();
    // While counting, this holds the text in between. `None` shows the value.
    let shown = RwSignal::new(None::<String>);
    let elapsed = StoredValue::new(0.0_f64);
    let started = StoredValue::new(false);
    let done = RwSignal::new(false);

    let visible = use_element_visibility(node);
    let reduced_motion = use_media_query("(prefers-reduced-motion: reduce)");

    let Pausable { pause, resume, .. } = use_raf_fn_with_options(
        move |frame| {
            elapsed.update_value(|ms| *ms += frame.delta);
            let progress = (elapsed.get_value() / DURATION_MS).min(1.0);
            let eased = 1.0 - (1.0 - progress).powi(4);
            match NumberText::parse(&value.get_untracked()) {
                Some(number) if progress < 1.0 => shown.set(Some(number.at(eased))),
                _ => {
                    shown.set(None);
                    done.set(true);
                }
            }
        },
        UseRafFnOptions::default().immediate(false),
    );

    Effect::new(move |_| {
        if done.get() {
            pause();
        }
    });

    Effect::new(move |_| {
        if !visible.get() || started.get_value() {
            return;
        }
        started.set_value(true);
        if reduced_motion.get_untracked() {
            return;
        }
        if let Some(number) = NumberText::parse(&value.get_untracked()) {
            shown.set(Some(number.at(0.0)));
            resume();
        }
    });

    view! { <span node_ref=node>{move || shown.get().unwrap_or_else(|| value.get())}</span> }
}

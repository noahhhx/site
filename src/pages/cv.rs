use leptos::prelude::*;
use leptos_meta::Title;

use crate::app::{EMAIL, GITHUB, Prompt, SIGNAL, SIGNAL_HANDLE};

/// Rendered from `content/cv.md` by `build.rs`.
const CV_HTML: &str = include_str!(concat!(env!("OUT_DIR"), "/cv.html"));

/// Private details for the PDF export (surname, phone, email). Entered in the
/// browser and kept in localStorage only, so they never reach the repo, the
/// build or the SSR HTML. Empty means "use the public default".
fn storage() -> Option<web_sys::Storage> {
    window().local_storage().ok().flatten()
}

/// A text field backed by a signal and persisted under `key` in localStorage.
fn private_field(key: &'static str) -> RwSignal<String> {
    let value = RwSignal::new(String::new());
    // Load after hydration so the server and first client render match.
    Effect::new(move |_| {
        if let Some(v) = storage().and_then(|s| s.get_item(key).ok().flatten()) {
            value.set(v);
        }
    });
    // Save on change; skip the first run so it can't clobber the stored value
    // with the empty initial one.
    Effect::new(move |prev: Option<()>| {
        let v = value.get();
        if prev.is_some()
            && let Some(s) = storage()
        {
            let _ = s.set_item(key, &v);
        }
    });
    value
}

fn field_input(label: &'static str, value: RwSignal<String>) -> impl IntoView {
    view! {
        <label>
            {label}
            <input type="text" bind:value=value/>
        </label>
    }
}

#[component]
pub fn Cv() -> impl IntoView {
    let surname = private_field("cv.surname");
    let phone = private_field("cv.phone");
    let email_override = private_field("cv.email");

    // Shift+E toggles the owner-only fields; visitors never see them.
    let editing = RwSignal::new(false);
    let toggle = window_event_listener(leptos::ev::keydown, move |ev| {
        let typing = document()
            .active_element()
            .is_some_and(|el| el.tag_name() == "INPUT");
        if ev.shift_key() && ev.key() == "E" && !typing {
            editing.update(|e| *e = !*e);
        }
    });
    on_cleanup(move || toggle.remove());

    let name = move || {
        let s = surname.with(|s| s.trim().to_owned());
        if s.is_empty() { "Noah".to_owned() } else { format!("Noah {s}") }
    };
    let email = move || {
        let e = email_override.with(|e| e.trim().to_owned());
        if e.is_empty() { EMAIL.to_owned() } else { e }
    };
    let contact = move || {
        let p = phone.with(|p| p.trim().to_owned());
        if p.is_empty() {
            view! { "Signal: " <a href=SIGNAL>{SIGNAL_HANDLE}</a> }.into_any()
        } else {
            let href = format!("tel:{}", p.replace(' ', ""));
            view! { "Phone: " <a href=href>{p}</a> }.into_any()
        }
    };

    view! {
        <Title text="cv · noah"/>
        <div class="cv-toolbar">
            <Prompt command="cat cv.md"/>
            <Show when=move || editing.get()>
                <div class="cv-details">
                    {field_input("surname", surname)}
                    {field_input("phone", phone)}
                    {field_input("email", email_override)}
                </div>
            </Show>
            <button on:click=|_| {
                let _ = window().print();
            }>"export pdf"</button>
        </div>
        <article class="cv">
            <h1>{name}</h1>
            <p>
                <em>"Senior Software Engineer & Team Lead · Java / Spring Boot"</em>
                <br/>
                "Email: " <a href=move || format!("mailto:{}", email())>{email}</a>
                " | GitHub: " <a href=GITHUB>{GITHUB}</a> " | " {contact}
            </p>
            <div inner_html=CV_HTML></div>
        </article>
    }
}

use leptos::prelude::*;
use leptos_meta::Title;

use crate::app::{EMAIL, GITHUB, Prompt, SIGNAL, SIGNAL_HANDLE};

/// Rendered from `content/cv.md` by `build.rs`.
const CV_HTML: &str = include_str!(concat!(env!("OUT_DIR"), "/cv.html"));

/// Private details for the PDF export. Entered in the browser and kept in
/// localStorage only, so they never reach the repo, the build or the SSR HTML.
/// Empty means "not set".
#[derive(Clone, Default)]
struct PdfDetails {
    surname: String,
    phone: String,
    email: String,
}

const KEYS: [&str; 3] = ["cv.surname", "cv.phone", "cv.email"];

fn storage() -> Option<web_sys::Storage> {
    window().local_storage().ok().flatten()
}

#[component]
pub fn Cv() -> impl IntoView {
    let details = RwSignal::new(PdfDetails::default());

    // Load after hydration so the server and first client render match.
    Effect::new(move |_| {
        if let Some(s) = storage() {
            let get = |k| s.get_item(k).ok().flatten().unwrap_or_default();
            details.set(PdfDetails {
                surname: get(KEYS[0]),
                phone: get(KEYS[1]),
                email: get(KEYS[2]),
            });
        }
    });

    let input = move |i: usize, label: &'static str| {
        let value = move || {
            details.with(|d| match i {
                0 => d.surname.clone(),
                1 => d.phone.clone(),
                _ => d.email.clone(),
            })
        };
        view! {
            <label>
                {label}
                <input
                    type="text"
                    prop:value=value
                    on:input:target=move |ev| {
                        let v = ev.target().value();
                        if let Some(s) = storage() {
                            let _ = s.set_item(KEYS[i], &v);
                        }
                        details.update(|d| match i {
                            0 => d.surname = v,
                            1 => d.phone = v,
                            _ => d.email = v,
                        });
                    }
                />
            </label>
        }
    };

    let name = move || {
        let s = details.with(|d| d.surname.trim().to_owned());
        if s.is_empty() { "Noah".to_owned() } else { format!("Noah {s}") }
    };
    let email = move || {
        let e = details.with(|d| d.email.trim().to_owned());
        if e.is_empty() { EMAIL.to_owned() } else { e }
    };
    let contact = move || {
        let p = details.with(|d| d.phone.trim().to_owned());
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
            <details class="cv-details">
                <summary>"pdf details"</summary>
                {input(0, "surname")}
                {input(1, "phone")}
                {input(2, "email")}
            </details>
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

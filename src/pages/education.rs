use dioxus::prelude::*;
use dioxus_sdk::time::use_interval;
use std::time::Duration;

/// Education page: UofK slideshow + Rust-style syntax-highlighted summary.
#[component]
pub fn Education() -> Element {
    let mut image = use_signal(|| 0);
    let images = [
        asset!("/images/uofk-slide1.jpg"),
        asset!("/images/uofk-slide2.jpg"),
        asset!("/images/uofk-slide3.jpg"),
    ];

    // Advance the slideshow every 2 seconds.
    // Respect prefers-reduced-motion: skip the advance so the slide stays on
    // the first image for users who disable animation. Re-evaluates live, so a
    // mid-session OS toggle pauses or resumes the slideshow.
    use_interval(Duration::from_secs(2), move |()| {
        let allow_motion = web_sys::window()
            .and_then(|window| window.match_media("(prefers-reduced-motion: no-preference)").ok().flatten())
            .is_none_or(|mql| mql.matches());
        if allow_motion {
            image.set((image() + 1) % images.len());
        }
    });
    rsx! {
        section { id: "Education",
            class: "flex min-h-screen w-full flex-wrap items-center justify-center gap-10 px-4 py-20",
            div { class: "image-section w-full max-w-lg transition-all",
                img {
                    src: images[image()],
                    class: "w-full rounded-xl border border-border shadow-lg",
                    alt: "University of Khartoum"
                }
            }
            div { class: "text-section w-full max-w-xl",
                div { class: "rounded-xl border border-border bg-card font-mono text-base leading-relaxed transition-transform hover:scale-[1.02]",
                    div { class: "border-b border-border px-4 py-2 text-primary",
                        "src/lib.rs"
                    }
                    div { class: "px-6 py-4",
                        span { class: "text-primary", "struct" }
                        " Education"
                        span { class: "text-primary", " {{" }
                        br {}

                        CodeField { tab: 1, name: "institute", kind: "String" }
                        CodeField { tab: 1, name: "department", kind: "String" }
                        CodeField { tab: 1, name: "degree", kind: "String" }
                        CodeField { tab: 1, name: "from", kind: "Date" }
                        CodeField { tab: 1, name: "till", kind: "Date" }

                        span { class: "text-primary", "}}" }
                        span { class: "text-[#7d53f0]", ";" }
                        br {}
                        br {}

                        span { class: "text-primary", "impl" }
                        " Default"
                        span { class: "text-[#7d53f0]", " for " }
                        "Education"
                        span { class: "text-primary", " {{" }
                        br {}

                        span { class: "text-[#7d53f0] ml-4", "fn" }
                        span { class: "text-primary", " default() " }
                        span { class: "text-[#7d53f0]", "-> " }
                        "Self"
                        span { class: "text-primary", " {{" }
                        br {}

                        span { class: "ml-4 text-primary", "Self" }
                        span { class: "text-primary", " {{" }
                        br {}

                        CodeValue { tab: 2, name: "institute", value: "\"UofK\"" }
                        CodeValue { tab: 2, name: "department", value: "\"Physics\"" }
                        CodeValue { tab: 2, name: "degree", value: "\"B.Sc (Honours)\"" }
                        CodeValue { tab: 2, name: "from", value: "2012", numeric: true }
                        CodeValue { tab: 2, name: "till", value: "2017", numeric: true }

                        span { class: "ml-8 text-primary", "}}" }
                        br {}
                        span { class: "ml-4 text-primary", "}}" }
                        br {}
                        span { class: "text-primary", "}}" }
                    }
                }
            }
        }
    }
}

#[component]
fn CodeField(tab: i32, name: &'static str, kind: &'static str) -> Element {
    let indent = if tab == 1 { "ml-4" } else { "ml-8" };
    rsx! {
        span { class: "{indent} inline-block text-[#968a83]", "{name}" }
        span { class: "text-[#7d53f0]", ":" }
        span { class: "text-primary", "{kind}" }
        span { class: "text-[#7d53f0]", "," }
        br {}
    }
}

#[component]
fn CodeValue(tab: i32, name: &'static str, value: &'static str, #[props(default = false)] numeric: bool) -> Element {
    let indent = if tab == 1 { "ml-4" } else { "ml-8" };
    rsx! {
        span { class: "{indent} inline-block text-[#968a83]", "{name}" }
        span { class: "text-[#7d53f0]", " : " }
        span { class: if numeric { "text-[#f0ed53]" } else { "text-[#53d8f0]" }, "{value}" }
        if !numeric {
            span { class: "text-[#53d8f0]", ".to_owned" }
            span { class: "text-primary", "()" }
        }
        span { class: "text-[#7d53f0]", "," }
        br {}
    }
}

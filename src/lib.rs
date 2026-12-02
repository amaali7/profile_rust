use dioxus::prelude::*;
// Modules
mod components;
mod pages;

pub mod ui {
    pub use crate::components::ui::*;
}

// Top-Level pages
use crate::components::navbar::NavBar;
use crate::pages::education::Education;
use crate::pages::experience::Experience;
use crate::pages::home::Home;
use crate::pages::info::Info;
use crate::pages::skills::Skills;

// dioxus-ui Button{href} renders a dioxus Link, which needs a Router context —
// this one-route Router exists only to provide it (the site itself is anchor-based).
#[derive(Routable, Clone, PartialEq)]
enum Route {
    #[route("/")]
    SiteRoot {},
}

#[component]
pub fn App() -> Element {
    rsx! {
        Router::<Route> {}
    }
}

#[component]
fn SiteRoot() -> Element {
    // dx generates a bare <html> tag in the static shell, so set the document
    // language at runtime (client-only) for correct AT pitch/pronunciation.
    use_effect(move || {
        if let Some(html) = web_sys::window()
            .and_then(|window| window.document())
            .and_then(|document| document.document_element())
        {
            let _ = html.set_attribute("lang", "en");
        }
    });
    rsx! {
        // Document head metadata
        head {
            title { "Abdallah Ali | Geospatial Software Engineer" }
            meta { charset: "UTF-8" }
            meta { name: "viewport", content: "width=device-width, initial-scale=1.0" }
            link { rel: "preconnect", href: "https://fonts.googleapis.com" }
            link { rel: "preconnect", href: "https://fonts.gstatic.com", crossorigin: "anonymous" }
            link { rel: "stylesheet", href: "https://fonts.googleapis.com/css2?family=Victor+Mono:ital,wght@0,300;0,400;0,500;0,600;0,700;1,400&display=swap" }
            link { rel: "stylesheet", href: asset!("/assets/tailwind.css") }
        }

        main {
            NavBar {}

            // Page order: Home → Experience → Skills → Education → Contact
            Home {}
            Experience {}
            Skills {}
            Education {}
            Info {}
        }
    }
}

use dioxus::prelude::*;
// Modules
mod components;
mod pages;

pub mod ui {
    pub use crate::components::ui::*;
}

// Top-Level pages
use crate::components::navbar::{NavBar, NavBarItem};
use crate::pages::education::Education;
use crate::pages::experience::Experience;
use crate::pages::home::Home;
use crate::pages::info::Info;
use crate::pages::skills::Skills;

#[component]
pub fn App() -> Element {
    let menu_open = use_signal(|| false);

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
            link { rel: "stylesheet", href: asset!("/style/main.scss") }
        }

        // Main content with router
        main {
            nav { class: "navbar",
                NavBar {
                    check: menu_open,
                    NavBarItem {
                        text: "p.home()".to_owned(),
                        link: "#Home".to_owned(),
                        check: menu_open
                    }
                    NavBarItem {
                        text: "p.experience()".to_owned(),
                        link: "#Experience".to_owned(),
                        check: menu_open
                    }
                    NavBarItem {
                        text: "p.skills()".to_owned(),
                        link: "#Skills".to_owned(),
                        check: menu_open
                    }
                    NavBarItem {
                        text: "p.education()".to_owned(),
                        link: "#Education".to_owned(),
                        check: menu_open
                    }
                    NavBarItem {
                        text: "p.info()".to_owned(),
                        link: "#Info".to_owned(),
                        check: menu_open
                    }
                }
            }

            // Page order: Home → Experience → Skills → Education → Contact
            Home {}
            Experience {}
            Skills {}
            Education {}
            Info {}
        }
    }
}

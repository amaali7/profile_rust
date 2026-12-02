use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::card::{Card, CardContent, CardDescription, CardFooter, CardHeader, CardTitle};
use dioxus::prelude::*;

/// Home page: ferris wheel of tech logos + profile summary card.
#[component]
pub fn Home() -> Element {
    rsx! {
        section { id: "Home",
            class: "flex min-h-screen w-full flex-wrap items-center justify-center gap-10 px-4 py-20",
            div { class: "images-container",
                div { class: "images",
                    div { class: "ferris-wheel",
                        img {
                            class: "personal-image",
                            src: asset!("/images/pi.jpg"),
                            alt: "Abdallah Mohamed Adam Ali"
                        }
                        div { class: "wheel", "aria-hidden": "true",
                            for i in 1..9 {
                                div { class: "cabin", style: "--i: {i}",
                                    img {
                                        src: cabin_image(i),
                                        alt: "",
                                    }
                                }
                            }
                        }
                    }
                }
            }
            div { class: "text",
                Card { class: "w-full max-w-xl",
                    CardHeader {
                        CardTitle { class: "font-mono text-primary", "p.home()" }
                        CardDescription { "Geospatial Software Engineer · Rust Backend" }
                    }
                    CardContent {
                        p { class: "max-w-[65ch] text-base leading-relaxed text-pretty text-foreground/90",
                            "Geospatial Software Engineer and Rust Backend Developer with experience building GIS applications, geospatial SaaS platforms, and enterprise backend systems. Contributed to the migration of a production geospatial platform from JavaScript/Express to a Rust-first architecture using Axum, PostgreSQL, SQLx, Clean Architecture, and Nix/NixOS deployment workflows. Skilled in Rust (Tokio, Axum, Dioxus), Python automation, ArcGIS API for JavaScript, React, SQL Server, REST API development, raster data processing, image services, and AI-assisted imagery analysis. Experienced in multi-tenant platforms, geospatial data workflows, RBAC/ABAC authorization, and reproducible infrastructure, with additional background in embedded systems and IoT."
                        }
                    }
                    CardFooter {
                        Button { href: "{asset!(\"/GIS_Resume_2026.pdf\")}", variant: ButtonVariant::Outline, class: "w-full",
                            "Download Resume"
                        }
                    }
                }
            }
        }
    }
}

/// The 8 wheel cabins keep their original logo order (Bash, Tokio, Nix, Dioxus, Aya, C, Rust, Python).
/// Decorative rotating decoration, so the images use empty alt text (the whole
/// wheel is `aria-hidden` — the tech list is already stated in the hero text).
fn cabin_image(i: i32) -> Asset {
    match i {
        1 => asset!("/images/Bash.png"),
        2 => asset!("/images/tokio.png"),
        3 => asset!("/images/nix.png"),
        4 => asset!("/images/dioxus.png"),
        5 => asset!("/images/aya.svg"),
        6 => asset!("/images/C.png"),
        7 => asset!("/images/rust.png"),
        _ => asset!("/images/Python.png"),
    }
}

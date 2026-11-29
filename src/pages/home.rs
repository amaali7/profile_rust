use dioxus::prelude::*;

/// Home page with profile summary and tech ferris wheel.
#[component]
pub fn Home() -> Element {
    rsx! {
        section { id: "Home", class: "page-section home-page",
            div { class: "images-container",
                div { class: "images",
                    div { class: "ferris-wheel",
                        img {
                            class: "personal-image",
                            src: asset!("/images/pi.jpg"),
                            alt: "Abdallah Mohamed Adam Ali"
                        }
                        div { class: "wheel",
                            div { class: "cabin cabin-1",
                                img {
                                    src: asset!("/images/Bash.png"),
                                    alt: "Bash"
                                }
                            }
                            div { class: "cabin cabin-2",
                                img {
                                    src: asset!("/images/tokio.png"),
                                    alt: "Tokio"
                                }
                            }
                            div { class: "cabin cabin-3",
                                img {
                                    src: asset!("/images/nix.png"),
                                    alt: "Nix"
                                }
                            }
                            div { class: "cabin cabin-4",
                                img {
                                    src: asset!("/images/dioxus.png"),
                                    alt: "Dioxus"
                                }
                            }
                            div { class: "cabin cabin-5",
                                img {
                                    src: asset!("/images/aya.svg"),
                                    alt: "Aya"
                                }
                            }
                            div { class: "cabin cabin-6",
                                img {
                                    src: asset!("/images/C.png"),
                                    alt: "C"
                                }
                            }
                            div { class: "cabin cabin-7",
                                img {
                                    src: asset!("/images/rust.png"),
                                    alt: "Rust"
                                }
                            }
                            div { class: "cabin cabin-8",
                                img {
                                    src: asset!("/images/Python.png"),
                                    alt: "Python"
                                }
                            }
                        }
                    }
                }
            }
            div { class: "text",
                div { class: "text-area",
                    div {
                        "Geospatial Software Engineer and Rust Backend Developer with experience building GIS applications, geospatial SaaS platforms, and enterprise backend systems. Contributed to the migration of a production geospatial platform from JavaScript/Express to a Rust-first architecture using Axum, PostgreSQL, SQLx, Clean Architecture, and Nix/NixOS deployment workflows. Skilled in Rust (Tokio, Axum, Dioxus), Python automation, ArcGIS API for JavaScript, React, SQL Server, REST API development, raster data processing, image services, and AI-assisted imagery analysis. Experienced in multi-tenant platforms, geospatial data workflows, RBAC/ABAC authorization, and reproducible infrastructure, with additional background in embedded systems and IoT."
                    }
                    a {
                        href: asset!("/GIS_Resume_2026.pdf"),
                        target: "_blank",
                        "Download Resume"
                    }
                }
            }
        }
    }
}

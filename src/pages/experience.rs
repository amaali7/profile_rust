use crate::components::ui::card::{Card, CardContent, CardDescription, CardHeader, CardTitle};
use dioxus::prelude::*;

/// Experience page: roles, projects, and teaching as card grids.
#[component]
pub fn Experience() -> Element {
    rsx! {
        section { id: "Experience", class: "w-full px-4 py-20",
            SectionTitle { title: "Professional Experience" }
            CardGrid {
                ExperienceCard {
                    logo: asset!("/images/geosyntra.svg"),
                    logo_alt: "GeoSyntra",
                    org: "GeoSyntra Platform",
                    org_link: Some("https://geosyntra.org"),
                    role: "Geospatial Software Engineer (Contributor)",
                    period: "Apr 2026 – Present",
                    body: "Contributed to the migration of a production geospatial SaaS platform from JavaScript/Express to a Rust-first architecture using Axum and Clean Architecture. Developed backend services across domain, application, infrastructure, interface, and API layers within a multi-crate Rust workspace. Implemented REST APIs, repository layers, and business services using PostgreSQL and SQLx; built authorization systems including RBAC, ABAC, tenant isolation, and field-level access controls. Contributed to GIS platform functionality, Dioxus web apps with React interoperability, and deployment automation using Nix Flakes, deploy-rs, and NixOS.",
                }
                ExperienceCard {
                    logo: asset!("/images/STEM.png"),
                    logo_alt: "STEM Education Sudan",
                    org: "STEM Education Sudan",
                    org_link: None,
                    role: "Course Instructor",
                    period: "Dec 2017 – Dec 2020",
                    body: "Delivered practical training in electronics, embedded systems, Arduino, ESP32, and ESP8266 development. Guided students through hands-on engineering projects, system design, and problem-solving exercises.",
                }
            }
            SectionTitle { title: "Projects" }
            CardGrid {
                ExperienceCard {
                    logo: asset!("/images/water.png"),
                    logo_alt: "Water Monitoring System",
                    org: "Python / IoT",
                    org_link: Some("https://github.com/amaali7/WHO"),
                    role: "Water Monitoring System",
                    period: "2018 – 2020",
                    body: "Developed a multi-zone water-quality monitoring platform with centralized administration and role-based access control. Implemented backend services for data ingestion, validation, trend analysis, and monitoring workflows. Automated data collection and reporting processes to support operational decision-making.",
                }
                ExperienceCard {
                    logo: asset!("/images/uv.png"),
                    logo_alt: "UV Sterilization System",
                    logo_tall: true,
                    org: "Embedded / IoT",
                    org_link: Some("https://github.com/amaali7/UV_Final"),
                    role: "UV Sterilization System",
                    period: "2019 – 2020",
                    body: "Engineered an IoT-based UV sterilization device integrating motion sensors, current sensors, wireless control, and alarm systems. Developed embedded firmware, system logic, and web-based management interfaces.",
                }
                ExperienceCard {
                    logo: asset!("/images/smsproxy.png"),
                    logo_alt: "SMS Automatic Response System",
                    org: "ESP32 / Backend",
                    org_link: Some("https://github.com/amaali7/ESP32-SMS"),
                    role: "SMS Automatic Response System",
                    period: "2019 – 2020",
                    body: "Developed an automated SMS processing platform supporting bidirectional communication between embedded devices and backend services. Implemented message-processing workflows, communication services, and device firmware.",
                }
            }
            SectionTitle { title: "Teaching Assistant" }
            CardGrid {
                ExperienceCard {
                    logo: asset!("/images/uofk.png"),
                    logo_alt: "University of Khartoum",
                    org: "University of Khartoum",
                    org_link: None,
                    role: "Physics Laboratories",
                    period: "2017 – 2020",
                    body: "Prepared and supervised undergraduate laboratory experiments. Maintained laboratory equipment and computer systems. Assisted students with scientific analysis, reporting, and experimentation.",
                }
                ExperienceCard {
                    logo: asset!("/images/almadain.jpg"),
                    logo_alt: "Almadin College for Science and Technology",
                    org: "Almadin College for Science and Technology",
                    org_link: None,
                    role: "Physics Laboratories",
                    period: "2017 – 2020",
                    body: "Prepared and supervised undergraduate laboratory experiments. Maintained laboratory equipment and computer systems. Assisted students with scientific analysis, reporting, and experimentation.",
                }
                ExperienceCard {
                    logo: asset!("/images/nileU.png"),
                    logo_alt: "The Nile College",
                    org: "The Nile College",
                    org_link: None,
                    role: "Physics Laboratories",
                    period: "2017 – 2020",
                    body: "Prepared and supervised undergraduate laboratory experiments. Maintained laboratory equipment and computer systems. Assisted students with scientific analysis, reporting, and experimentation.",
                }
            }
        }
    }
}

#[component]
fn SectionTitle(title: String) -> Element {
    rsx! {
        h1 {
            class: "mx-auto mt-10 mb-12 w-fit rounded-lg border-2 border-primary px-4 py-2 text-2xl font-light tracking-wide text-primary transition-all hover:scale-110 hover:bg-primary hover:text-primary-foreground first-of-type:mt-0",
            "{title}"
        }
    }
}

#[component]
fn CardGrid(children: Element) -> Element {
    rsx! {
        div { class: "mx-auto flex max-w-6xl flex-wrap items-stretch justify-center gap-6", {children} }
    }
}

#[component]
fn ExperienceCard(
    logo: Asset,
    logo_alt: String,
    org: String,
    org_link: Option<&'static str>,
    role: String,
    period: String,
    body: String,
    #[props(default = false)] logo_tall: bool,
) -> Element {
    rsx! {
        Card { class: "w-full max-w-md transition-transform hover:scale-[1.02] md:w-[30rem]",
            CardHeader { class: "flex-row items-center gap-3",
                img { src: logo, alt: "{logo_alt}", class: if logo_tall { "h-14 rounded-lg" } else { "h-12 w-12 rounded-lg object-contain" } }
                CardTitle { class: "font-normal",
                    if let Some(link) = org_link {
                        a { href: "{link}", target: "_blank", rel: "noopener noreferrer", class: "transition-colors hover:text-primary", "{org}" }
                    } else {
                        "{org}"
                    }
                }
            }
            CardContent {
                CardDescription { class: "mb-1 font-mono text-xs", "{period}" }
                p { class: "font-medium text-primary", "{role}" }
                p { class: "mt-2 text-base leading-relaxed text-pretty text-foreground/90", "{body}" }
            }
        }
    }
}

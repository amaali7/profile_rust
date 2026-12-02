use crate::components::ui::badge::Badge;
use crate::components::ui::badge::BadgeVariant;
use crate::components::ui::card::{Card, CardContent, CardHeader, CardTitle};
use dioxus::prelude::*;

/// Skills page — categories of skill badges in a responsive grid.
#[component]
pub fn Skills() -> Element {
    rsx! {
        section { id: "Skills", class: "w-full px-4 py-20",
            div { class: "mx-auto grid max-w-6xl grid-cols-1 justify-center gap-6 sm:grid-cols-2 lg:grid-cols-4",
                SkillColumn { title: "Backend", skills: &["Rust", "Axum", "Tokio", "PostgreSQL", "SQLx", "REST APIs", "SQL Server"] }
                SkillColumn { title: "GIS", skills: &["ArcGIS JS API", "ArcGIS REST", "Raster Processing", "Image Services", "Spatial Visualization", "Remote Sensing", "Python Automation"] }
                SkillColumn { title: "Frontend & Infra", skills: &["Dioxus", "React", "JavaScript", "HTML / CSS", "NixOS", "deploy-rs", "Linux / Git"] }
                SkillColumn { title: "Security & IoT", skills: &["RBAC / ABAC", "JWT Auth", "Tenant Isolation", "ESP32 / ESP8266", "Raspberry Pi", "Firmware", "IoT Integration"] }
            }
        }
    }
}

#[component]
fn SkillColumn(title: &'static str, skills: &'static [&'static str]) -> Element {
    rsx! {
        Card { class: "transition-transform hover:scale-[1.02]",
            CardHeader { CardTitle { class: "text-center font-normal text-primary", "{title}" } }
            CardContent { class: "flex flex-wrap justify-center gap-2",
                for skill in skills {
                    Badge { variant: BadgeVariant::Secondary, "{skill}" }
                }
            }
        }
    }
}

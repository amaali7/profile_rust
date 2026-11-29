use dioxus::prelude::*;

/// Skills page — listing matched to the portfolio skills grid.
#[component]
pub fn Skills() -> Element {
    rsx! {
        section { id: "Skills", class: "page-section skills-page",
            div { class: "skills-column",
                h1 { class: "rounded-header", "Backend" }
                h6 { class: "skill", "Rust" }
                h6 { class: "skill", "Axum" }
                h6 { class: "skill", "Tokio" }
                h6 { class: "skill", "PostgreSQL" }
                h6 { class: "skill", "SQLx" }
                h6 { class: "skill", "REST APIs" }
                h6 { class: "skill", "SQL Server" }
            }
            div { class: "skills-column",
                h1 { class: "rounded-header", "GIS" }
                h6 { class: "skill", "ArcGIS JS API" }
                h6 { class: "skill", "ArcGIS REST" }
                h6 { class: "skill", "Raster Processing" }
                h6 { class: "skill", "Image Services" }
                h6 { class: "skill", "Spatial Visualization" }
                h6 { class: "skill", "Remote Sensing" }
                h6 { class: "skill", "Python Automation" }
            }
            div { class: "skills-column",
                h1 { class: "rounded-header", "Frontend & Infra" }
                h6 { class: "skill", "Dioxus" }
                h6 { class: "skill", "React" }
                h6 { class: "skill", "JavaScript" }
                h6 { class: "skill", "HTML / CSS" }
                h6 { class: "skill", "NixOS" }
                h6 { class: "skill", "deploy-rs" }
                h6 { class: "skill", "Linux / Git" }
            }
            div { class: "skills-column",
                h1 { class: "rounded-header", "Security & IoT" }
                h6 { class: "skill", "RBAC / ABAC" }
                h6 { class: "skill", "JWT Auth" }
                h6 { class: "skill", "Tenant Isolation" }
                h6 { class: "skill", "ESP32 / ESP8266" }
                h6 { class: "skill", "Raspberry Pi" }
                h6 { class: "skill", "Firmware" }
                h6 { class: "skill", "IoT Integration" }
            }
        }
    }
}

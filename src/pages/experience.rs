use dioxus::prelude::*;

/// Experience page covering professional roles, projects, and teaching.
#[component]
pub fn Experience() -> Element {
    rsx! {
        section { id: "Experience", class: "page-section experience-page",
            h1 { class: "rounded-header", "Professional Experience" }
            div { class: "container",
                div { class: "card",
                    div { class: "top-box",
                        div { class: "logo",
                            img {
                                src: asset!("/images/geosyntra.svg"),
                                alt: "GeoSyntra",
                                class: "mada"
                            }
                        }
                        h1 {
                            a {
                                href: "https://geosyntra.org",
                                class: "card-link",
                                target: "_blank",
                                rel: "noopener noreferrer",
                                "GeoSyntra Platform"
                            }
                        }
                    }
                    div { class: "main-box",
                        h1 { class: "header", "Geospatial Software Engineer (Contributor)" }
                        h6 { class: "span", "Apr 2026 – Present" }
                        p { class: "body",
                            "Contributed to the migration of a production geospatial SaaS platform from JavaScript/Express to a Rust-first architecture using Axum and Clean Architecture. "
                            "Developed backend services across domain, application, infrastructure, interface, and API layers within a multi-crate Rust workspace. "
                            "Implemented REST APIs, repository layers, and business services using PostgreSQL and SQLx; built authorization systems including RBAC, ABAC, tenant isolation, and field-level access controls. "
                            "Contributed to GIS platform functionality, Dioxus web apps with React interoperability, and deployment automation using Nix Flakes, deploy-rs, and NixOS."
                        }
                    }
                }

                div { class: "card",
                    div { class: "top-box",
                        div { class: "logo",
                            img {
                                src: asset!("/images/STEM.png"),
                                alt: "STEM Education Sudan",
                                class: "mada"
                            }
                        }
                        h1 { "STEM Education Sudan" }
                    }
                    div { class: "main-box",
                        h1 { class: "header", "Course Instructor" }
                        h6 { class: "span", "Dec 2017 – Dec 2020" }
                        p { class: "body",
                            "Delivered practical training in electronics, embedded systems, Arduino, ESP32, and ESP8266 development. "
                            "Guided students through hands-on engineering projects, system design, and problem-solving exercises."
                        }
                    }
                }
            }

            h1 { class: "rounded-header", "Projects" }
            div { class: "container",
                div { class: "card",
                    div { class: "top-box",
                        div { class: "logo",
                            img {
                                src: asset!("/images/water.png"),
                                alt: "Water Monitoring System",
                                class: "mada"
                            }
                        }
                        h1 {
                            a {
                                href: "https://github.com/amaali7/WHO",
                                class: "card-link",
                                target: "_blank",
                                rel: "noopener noreferrer",
                                "Python / IoT"
                            }
                        }
                    }
                    div { class: "main-box",
                        h1 { class: "header", "Water Monitoring System" }
                        h6 { class: "span", "2018 – 2020" }
                        p { class: "body",
                            "Developed a multi-zone water-quality monitoring platform with centralized administration and role-based access control. "
                            "Implemented backend services for data ingestion, validation, trend analysis, and monitoring workflows. "
                            "Automated data collection and reporting processes to support operational decision-making."
                        }
                    }
                }

                div { class: "card",
                    div { class: "top-box",
                        div { class: "logo",
                            img {
                                src: asset!("/images/uv.png"),
                                alt: "UV Sterilization System",
                                style: "height: 110px",
                                class: "mada"
                            }
                        }
                        h1 {
                            a {
                                href: "https://github.com/amaali7/UV_Final",
                                class: "card-link",
                                target: "_blank",
                                rel: "noopener noreferrer",
                                "Embedded / IoT"
                            }
                        }
                    }
                    div { class: "main-box",
                        h1 { class: "header", "UV Sterilization System" }
                        h6 { class: "span", "2019 – 2020" }
                        p { class: "body",
                            "Engineered an IoT-based UV sterilization device integrating motion sensors, current sensors, wireless control, and alarm systems. "
                            "Developed embedded firmware, system logic, and web-based management interfaces."
                        }
                    }
                }

                div { class: "card",
                    div { class: "top-box",
                        div { class: "logo",
                            img {
                                src: asset!("/images/smsproxy.png"),
                                alt: "SMS Automatic Response System",
                                class: "mada"
                            }
                        }
                        h1 {
                            a {
                                href: "https://github.com/amaali7/ESP32-SMS",
                                class: "card-link",
                                target: "_blank",
                                rel: "noopener noreferrer",
                                "ESP32 / Backend"
                            }
                        }
                    }
                    div { class: "main-box",
                        h1 { class: "header", "SMS Automatic Response System" }
                        h6 { class: "span", "2019 – 2020" }
                        p { class: "body",
                            "Developed an automated SMS processing platform supporting bidirectional communication between embedded devices and backend services. "
                            "Implemented message-processing workflows, communication services, and device firmware."
                        }
                    }
                }
            }

            h1 { class: "rounded-header", "Teaching Assistant" }
            div { class: "container",
                div { class: "card",
                    div { class: "top-box",
                        div { class: "logo",
                            img {
                                src: asset!("/images/uofk.png"),
                                alt: "University of Khartoum",
                                class: "mada"
                            }
                        }
                        h1 { "University of Khartoum" }
                    }
                    div { class: "main-box",
                        h1 { class: "header", "Physics Laboratories" }
                        h6 { class: "span", "2017 – 2020" }
                        p { class: "body",
                            "Prepared and supervised undergraduate laboratory experiments. "
                            "Maintained laboratory equipment and computer systems. "
                            "Assisted students with scientific analysis, reporting, and experimentation."
                        }
                    }
                }

                div { class: "card",
                    div { class: "top-box",
                        div { class: "logo",
                            img {
                                src: asset!("/images/almadain.jpg"),
                                alt: "Almadin College for Science and Technology",
                                class: "mada"
                            }
                        }
                        h1 { "Almadin College for Science and Technology" }
                    }
                    div { class: "main-box",
                        h1 { class: "header", "Physics Laboratories" }
                        h6 { class: "span", "2017 – 2020" }
                        p { class: "body",
                            "Prepared and supervised undergraduate laboratory experiments. "
                            "Maintained laboratory equipment and computer systems. "
                            "Assisted students with scientific analysis, reporting, and experimentation."
                        }
                    }
                }

                div { class: "card mas",
                    div { class: "top-box",
                        div { class: "logo",
                            img {
                                src: asset!("/images/nileU.png"),
                                alt: "The Nile College",
                                class: "mada"
                            }
                        }
                        h1 { "The Nile College" }
                    }
                    div { class: "main-box",
                        h1 { class: "header", "Physics Laboratories" }
                        h6 { class: "span", "2017 – 2020" }
                        p { class: "body",
                            "Prepared and supervised undergraduate laboratory experiments. "
                            "Maintained laboratory equipment and computer systems. "
                            "Assisted students with scientific analysis, reporting, and experimentation."
                        }
                    }
                }
            }
        }
    }
}

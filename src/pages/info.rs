use dioxus::prelude::*;

/// References and contact information page.
#[component]
pub fn Info() -> Element {
    rsx! {
        section { id: "Info", class: "page-section info-page",
            h1 { class: "rounded-header", "References" }
            div { class: "info",
                div { class: "card",
                    div { class: "top-box",
                        h1 { "Alnadhief Hamed Ahmed Alfedeel" }
                    }
                    div { class: "main-box",
                        div { class: "element",
                            span { class: "header el",
                                "Position: "
                                span { "Assistant Professor" }
                            }
                        }
                        div { class: "element",
                            span { class: "header el",
                                "At: "
                                span { "University of Khartoum" }
                            }
                        }
                        div { class: "element",
                            span { class: "header el",
                                "Phone: "
                                a { href: "tel:+966559619769",
                                    span { "+96-65-5961-9769" }
                                }
                                " "
                                a { href: "tel:+249124662377",
                                    span { "+249-124-662-377" }
                                }
                                " "
                                a { href: "tel:+249123816018",
                                    span { "+249-123-816-018" }
                                }
                            }
                        }
                        div { class: "element",
                            span { class: "header el",
                                "Email: "
                                span { "alfaln001@uofk.edu, anadief@gmail.com" }
                            }
                        }
                    }
                }
                div { class: "card",
                    div { class: "top-box",
                        h1 { "Aymen Hamid" }
                    }
                    div { class: "main-box",
                        div { class: "element",
                            span { class: "header el",
                                "Position: "
                                span { "Assistant Professor" }
                            }
                        }
                        div { class: "element",
                            span { class: "header el",
                                "At: "
                                span { "University of Khartoum" }
                            }
                        }
                        div { class: "element",
                            span { class: "header el",
                                "Phone: "
                                a { href: "tel:+249912253710",
                                    span { "+249-912-253-710" }
                                }
                            }
                        }
                        div { class: "element",
                            span { class: "header el",
                                "Email: "
                                span { "aymanimh@gmail.com, aihamid@uok.edu" }
                            }
                        }
                    }
                }
            }
            div { class: "contact",
                h1 { class: "rounded-header", "Contact" }
                div { class: "contact-element",
                    div { class: "element",
                        span { class: "header el",
                            "Name: "
                            span { "Abdallah Mohamed Adam Ali" }
                        }
                    }
                }
                div { class: "contact-element",
                    div { class: "element",
                        span { class: "header el",
                            "Title: "
                            span { "Geospatial Software Engineer | Rust Backend Engineer" }
                        }
                    }
                }
                div { class: "contact-element",
                    div { class: "element",
                        span { class: "header el",
                            "Phone: "
                            a { href: "tel:+201147617586",
                                span { "+20 11 4761 7586" }
                            }
                        }
                    }
                    " "
                    div { class: "element",
                        span { class: "header el",
                            "Email: "
                            a { href: "mailto:amaali1991@gmail.com",
                                span { "amaali1991@gmail.com" }
                            }
                        }
                    }
                }
                div { class: "contact-element",
                    div { class: "element",
                        span { class: "header el",
                            "Address: "
                            span { "Cairo, Egypt" }
                        }
                    }
                }
                div { id: "Contact", class: "contact-links",
                    a {
                        href: "https://github.com/amaali7",
                        target: "_blank",
                        rel: "noopener noreferrer",
                        class: "contact-link",
                        "GitHub"
                    }
                    a {
                        href: "https://www.linkedin.com/in/abdallah-adam-489aab153",
                        target: "_blank",
                        rel: "noopener noreferrer",
                        class: "contact-link",
                        "LinkedIn"
                    }
                    a {
                        href: "https://geosyntra.org",
                        target: "_blank",
                        rel: "noopener noreferrer",
                        class: "contact-link",
                        "GeoSyntra"
                    }
                }
            }
        }
    }
}

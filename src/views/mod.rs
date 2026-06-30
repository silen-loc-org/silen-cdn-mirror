//! HTML views and components

use crate::docs::format_size;
use crate::files::{FileInfo, SKILL_FILES, VENDOR_FILES};
use maud::{Markup, html};

/// Render a file row for the vendor files table
pub fn file_row(file: &FileInfo, base_url: &str) -> Markup {
    let size = format_size(file.size);
    let cdn_url = format!("{}/{}", base_url, file.path);
    let download_url = format!("curl {}/{} > {}", base_url, file.path, file.name);

    html! {
        tr class="bb b--black-10 hover-bg-light-gray" {
            td class="pa2" { (file.name) }
            td class="pa2" { (size) }
            td class="pa2" { code class="f5" { (cdn_url) } }
            td class="pa2" { code class="f5" { (download_url) } }
        }
    }
}

/// Render a skill row for the documentation table
pub fn skill_row(file: &FileInfo, base_url: &str) -> Markup {
    let name = file.name;
    let description = crate::docs::get_skill_description(name);
    let download_url = format!("{}/docs/{}", base_url, file.path);

    html! {
        tr class="bb b--black-10 hover-bg-light-gray" {
            td class="pa2 fw6" { (name) }
            td class="pa2" { (description) }
            td class="pa2" { code class="f5" { (download_url) } }
        }
    }
}

/// Render the main index page
pub fn index_page(base_url: &str) -> Markup {
    html! {
        (maud::DOCTYPE)
        html lang="en" {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1";
                title { "fixi CDN" }
                link rel="stylesheet" href=(format!("{}/tachyons.css", base_url));
                script src=(format!("{}/the-fixi-project@0.1.1.min.js", base_url)) { }
            }
            body class="ma0 pa0 min-vh-100 bg-near-white" {
                (header())
                main class="pa4" {
                    (vendor_section(base_url))
                    (docs_section(base_url))
                }
            }
        }
    }
}

/// Render the header
fn header() -> Markup {
    html! {
        header class="bg-black" {
            div class="pa3" {
                h1 class="f2 fw7 lh-solid tracked-tight ma0 white" {
                    "fixi CDN"
                }
                p class="f4 fw4 lh-copy mt1 mb0 white-70" {
                    "Static CDN for fixi, moxi, paxi, ssexi, and rexi"
                }
            }
        }
    }
}

/// Render the vendor files section
fn vendor_section(base_url: &str) -> Markup {
    html! {
        section class="mb5" {
            h2 class="f3 fw6 mb3" { "Vendor Files" }
            p class="mb3" { "Pre-built JavaScript and CSS files ready to use." }

            div class="overflow-auto" {
                table class="collapse" {
                    thead {
                        tr class="bb b--black-10" {
                            th class="pa2 tl f5 fw6" { "File" }
                            th class="pa2 tl f5 fw6" { "Size" }
                            th class="pa2 tl f5 fw6" { "CDN URL" }
                            th class="pa2 tl f5 fw6" { "Download" }
                        }
                    }
                    tbody {
                        @for file in VENDOR_FILES {
                            (file_row(file, base_url))
                        }
                    }
                }
            }
        }
    }
}

/// Render the documentation section
fn docs_section(base_url: &str) -> Markup {
    html! {
        section class="mb5" {
            h2 class="f3 fw6 mb3" { "Documentation" }
            p class="mb3" { "Skill documentation for the fixi ecosystem." }

            div class="overflow-auto" {
                table class="collapse" {
                    thead {
                        tr class="bb b--black-10" {
                            th class="pa2 tl f5 fw6" { "Skill" }
                            th class="pa2 tl f5 fw6" { "Description" }
                            th class="pa2 tl f5 fw6" { "Download" }
                        }
                    }
                    tbody {
                        @for file in SKILL_FILES {
                            (skill_row(file, base_url))
                        }
                    }
                }
            }
        }
    }
}

//! HTML views and components

use crate::docs::format_size;
use crate::files::{FileInfo, VENDOR_FILES, SKILL_FILES};
use maud::{html, Markup, PreEscaped};

/// Render a file row for the vendor files table
pub fn file_row(file: &FileInfo) -> Markup {
    let size = format_size(file.size);
    let cdn_url = format!("https://cdn.silen.dev/{}", file.path);
    let download_url = format!("https://cdn.silen.dev/{}", file.path);
    
    html! {
        tr class="bb b--black-10 hover-bg-light-gray" {
            td class="pa2" { (file.name) }
            td class="pa2" { (size) }
            td class="pa2" { code class="f5" { (cdn_url) } }
            td class="pa2" { code class="f5" { (PreEscaped(format!("curl -O {}", download_url))) } }
        }
    }
}

/// Render a skill row for the documentation table
pub fn skill_row(file: &FileInfo) -> Markup {
    let name = file.name;
    let description = crate::docs::get_skill_description(name);
    let view_url = format!("/docs/{}", file.path);
    
    html! {
        tr class="bb b--black-10 hover-bg-light-gray" {
            td class="pa2 fw6" { (name) }
            td class="pa2" { (description) }
            td class="pa2" { a class="link f5" href=(view_url) { "View" } }
        }
    }
}

/// Render the main index page
pub fn index_page() -> Markup {
    html! {
        (maud::DOCTYPE)
        html lang="en" {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1";
                title { "fixi CDN" }
                style { (PreEscaped(String::from_utf8_lossy(crate::files::TACHYONS_CSS))) }
                script { (PreEscaped(String::from_utf8_lossy(crate::files::FIXI_JS))) }
            }
            body class="ma0 pa0 min-vh-100 bg-near-white" {
                (header())
                main class="pa4" {
                    (vendor_section())
                    (docs_section())
                    (quick_start_section())
                }
                (footer())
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
fn vendor_section() -> Markup {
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
                            (file_row(file))
                        }
                    }
                }
            }
        }
    }
}

/// Render the documentation section
fn docs_section() -> Markup {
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
                            th class="pa2 tl f5 fw6" { "View" }
                        }
                    }
                    tbody {
                        @for file in SKILL_FILES {
                            (skill_row(file))
                        }
                    }
                }
            }
        }
    }
}

/// Render the quick start section
fn quick_start_section() -> Markup {
    html! {
        section class="mb5" {
            h2 class="f3 fw6 mb3" { "Quick Start" }
            
            div class="bg-light-gray pa3 br2" {
                h3 class="f4 fw6 mb2" { "Using fixi with CDN" }
                pre class="pa2 bg-black-10 code overflow-auto" {
                    code {
                        (PreEscaped("<script src=\"https://cdn.silen.dev/the-fixi-project@0.1.1.min.js\"></script>\n\n<!-- Simple button that loads content -->\n<button fx-action=\"/api/data\" fx-target=\"#output\" fx-swap=\"innerHTML\">\n  Load Data\n</button>\n<div id=\"output\"></div>"))
                    }
                }
            }
            
            div class="bg-light-gray pa3 br2 mt3" {
                h3 class="f4 fw6 mb2" { "Download with curl" }
                pre class="pa2 bg-black-10 code overflow-auto" {
                    code {
                        (PreEscaped("# Download the fixi bundle\ncurl -O https://cdn.silen.dev/the-fixi-project@0.1.1.min.js\n\n# Download tachyons CSS\ncurl -O https://cdn.silen.dev/tachyons.css"))
                    }
                }
            }
        }
    }
}

/// Render the footer
fn footer() -> Markup {
    html! {
        footer class="bg-black-10 pa3" {
            p class="f5 fw4 lh-copy white-70" {
                "Powered by "
                a class="link white-70" href="https://github.com/11ty/fixi" { "fixi" }
                ", "
                a class="link white-70" href="https://github.com/lf-gales/moxi" { "moxi" }
                ", "
                a class="link white-70" href="https://github.com/lf-gales/paxi" { "paxi" }
                ", "
                a class="link white-70" href="https://github.com/lf-gales/ssexi" { "ssexi" }
                ", "
                a class="link white-70" href="https://github.com/lf-gales/rexi" { "rexi" }
                ". Served by Actix-Web."
            }
        }
    }
}

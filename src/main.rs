use actix_web::{get, App, HttpRequest, HttpResponse, HttpServer, Responder};
use maud::{DOCTYPE, html, Markup, PreEscaped};
use std::path::PathBuf;

// Embedded files
static TACHYONS_CSS: &[u8] = include_bytes!("../vendor/tachyons.css");
static FIXI_JS: &[u8] = include_bytes!("../vendor/the-fixi-project@0.1.1.min.js");

// Embedded skill files
static FIXI_SKILL: &str = include_str!("../.vibe/skills/fixi/skill.md");
static MOXI_SKILL: &str = include_str!("../.vibe/skills/moxi/skill.md");
static PAXI_SKILL: &str = include_str!("../.vibe/skills/paxi/skill.md");
static SSEXI_SKILL: &str = include_str!("../.vibe/skills/ssexi/skill.md");
static REXI_SKILL: &str = include_str!("../.vibe/skills/rexi/skill.md");

struct FileInfo {
    name: &'static str,
    path: &'static str,
    size: usize,
}

const VENDOR_FILES: &[FileInfo] = &[
    FileInfo {
        name: "tachyons.css",
        path: "tachyons.css",
        size: TACHYONS_CSS.len(),
    },
    FileInfo {
        name: "the-fixi-project@0.1.1.min.js",
        path: "the-fixi-project@0.1.1.min.js",
        size: FIXI_JS.len(),
    },
];

const SKILL_FILES: &[FileInfo] = &[
    FileInfo {
        name: "fixi",
        path: "fixi",
        size: FIXI_SKILL.len(),
    },
    FileInfo {
        name: "moxi",
        path: "moxi",
        size: MOXI_SKILL.len(),
    },
    FileInfo {
        name: "paxi",
        path: "paxi",
        size: PAXI_SKILL.len(),
    },
    FileInfo {
        name: "ssexi",
        path: "ssexi",
        size: SSEXI_SKILL.len(),
    },
    FileInfo {
        name: "rexi",
        path: "rexi",
        size: REXI_SKILL.len(),
    },
];

fn format_size(bytes: usize) -> String {
    const KB: usize = 1024;
    const MB: usize = KB * 1024;
    
    if bytes >= MB {
        format!("{:.2} MB", bytes as f64 / MB as f64)
    } else if bytes >= KB {
        format!("{:.2} KB", bytes as f64 / KB as f64)
    } else {
        format!("{} B", bytes)
    }
}

fn get_skill_content(name: &str) -> Option<&'static str> {
    match name {
        "fixi" => Some(FIXI_SKILL),
        "moxi" => Some(MOXI_SKILL),
        "paxi" => Some(PAXI_SKILL),
        "ssexi" => Some(SSEXI_SKILL),
        "rexi" => Some(REXI_SKILL),
        _ => None,
    }
}

fn get_skill_description(name: &str) -> &str {
    match name {
        "fixi" => "Miniature htmx for AJAX/HTML swaps",
        "moxi" => "Client-side scripting with declarative attributes",
        "paxi" => "HTML morphing for state-preserving DOM swaps",
        "ssexi" => "Server-Sent Events support for real-time streaming",
        "rexi" => "Fluent fetch API wrapper for JSON calls",
        _ => "Documentation",
    }
}

fn file_row(file: &FileInfo) -> Markup {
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

fn skill_row(file: &FileInfo) -> Markup {
    let name = file.name;
    let description = get_skill_description(name);
    let view_url = format!("/docs/{}", file.path);
    
    html! {
        tr class="bb b--black-10 hover-bg-light-gray" {
            td class="pa2 fw6" { (name) }
            td class="pa2" { (description) }
            td class="pa2" { a class="link f5" href=(view_url) { "View" } }
        }
    }
}

fn parse_markdown(content: &str) -> String {
    let mut output = String::new();
    let mut in_code_block = false;
    let mut in_list = false;
    let mut in_table = false;
    
    for line in content.lines() {
        let trimmed = line.trim();
        
        if trimmed.starts_with("# ") {
            output.push_str(&format!("<h1>{}</h1>", &trimmed[2..]));
        } else if trimmed.starts_with("## ") {
            output.push_str(&format!("<h2>{}</h2>", &trimmed[3..]));
        } else if trimmed.starts_with("### ") {
            output.push_str(&format!("<h3>{}</h3>", &trimmed[4..]));
        } else if trimmed.starts_with("#### ") {
            output.push_str(&format!("<h4>{}</h4>", &trimmed[5..]));
        } else if trimmed.starts_with("---") {
            continue;
        } else if trimmed.starts_with("```html") || trimmed.starts_with("```javascript") || trimmed.starts_with("```") {
            output.push_str("<pre class=\"pa2 bg-black-10 code overflow-auto\">");
            in_code_block = true;
        } else if trimmed == "```" {
            output.push_str("</pre>");
            in_code_block = false;
        } else if in_code_block {
            output.push_str(line);
            output.push('\n');
        } else if trimmed.starts_with("| ") {
            if !in_table {
                output.push_str("<table class=\"collapse\">");
                in_table = true;
            }
            let cells: Vec<&str> = trimmed.split('|').map(|s| s.trim()).filter(|s| !s.is_empty()).collect();
            if cells.len() > 1 {
                output.push_str("<tr>");
                for cell in cells {
                    output.push_str(&format!("<td class=\"pa2 tl\">{}<td>", cell));
                }
                output.push_str("</tr>");
            }
        } else if in_table && trimmed.is_empty() {
            in_table = false;
            output.push_str("</table>");
        } else if trimmed.starts_with("- ") || trimmed.starts_with("* ") {
            if !in_list {
                output.push_str("<ul>");
                in_list = true;
            }
            output.push_str(&format!("<li>{}</li>", &trimmed[2..]));
        } else if in_list && trimmed.is_empty() {
            in_list = false;
            output.push_str("</ul>");
        } else if trimmed.starts_with("> ") {
            output.push_str(&format!("<blockquote>{}</blockquote>", &trimmed[2..]));
        } else if trimmed.is_empty() {
            output.push_str("<br>");
        } else {
            if in_list {
                in_list = false;
                output.push_str("</ul>");
            }
            if in_table {
                in_table = false;
                output.push_str("</table>");
            }
            output.push_str(&format!("<p>{}</p>", trimmed));
        }
    }
    
    if in_code_block {
        output.push_str("</pre>");
    }
    if in_list {
        output.push_str("</ul>");
    }
    if in_table {
        output.push_str("</table>");
    }
    
    output
}

#[get("/")]
async fn index() -> impl Responder {
    html! {
        (DOCTYPE)
        html lang="en" {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1";
                title { "fixi CDN" }
                style { (PreEscaped(String::from_utf8_lossy(TACHYONS_CSS))) }
                script { (PreEscaped(String::from_utf8_lossy(FIXI_JS))) }
            }
            body class="ma0 pa0 min-vh-100 bg-near-white" {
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
                main class="pa4" {
                    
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
    }
}

#[get("/tachyons.css")]
async fn serve_tachyons() -> impl Responder {
    HttpResponse::Ok()
        .content_type("text/css")
        .body(TACHYONS_CSS)
}

#[get("/the-fixi-project@0.1.1.min.js")]
async fn serve_fixi_js() -> impl Responder {
    HttpResponse::Ok()
        .content_type("application/javascript")
        .body(FIXI_JS)
}

#[get("/docs/{name}")]
async fn serve_docs(req: HttpRequest) -> impl Responder {
    let name: PathBuf = req.match_info().query("name").parse().unwrap();
    let skill_name = name.to_string_lossy();
    
    if let Some(content) = get_skill_content(&skill_name) {
        let html_content = parse_markdown(content);
        return HttpResponse::Ok().content_type("text/html").body(html_content);
    }
    
    HttpResponse::NotFound().body("Documentation not found")
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    println!("Starting fixi CDN server on http://localhost:8080");
    
    HttpServer::new(|| {
        App::new()
            .service(index)
            .service(serve_tachyons)
            .service(serve_fixi_js)
            .service(serve_docs)
    })
    .bind(("0.0.0.0", 8080))?
    .run()
    .await
}

//! Documentation serving and markdown parsing

use crate::files::*;
use actix_web::{HttpRequest, HttpResponse, Responder, get};
use std::path::PathBuf;

/// Get skill content by name
pub fn get_skill_content(name: &str) -> Option<&'static str> {
    match name {
        "fixi" => Some(FIXI_SKILL),
        "moxi" => Some(MOXI_SKILL),
        "paxi" => Some(PAXI_SKILL),
        "ssexi" => Some(SSEXI_SKILL),
        "rexi" => Some(REXI_SKILL),
        _ => None,
    }
}

/// Get skill description by name
pub fn get_skill_description(name: &str) -> &str {
    match name {
        "fixi" => "Miniature htmx for AJAX/HTML swaps",
        "moxi" => "Client-side scripting with declarative attributes",
        "paxi" => "HTML morphing for state-preserving DOM swaps",
        "ssexi" => "Server-Sent Events support for real-time streaming",
        "rexi" => "Fluent fetch API wrapper for JSON calls",
        _ => "Documentation",
    }
}

/// Format file size in human-readable format
pub fn format_size(bytes: usize) -> String {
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

/// Parse markdown to HTML
pub fn parse_markdown(content: &str) -> String {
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
        } else if trimmed.starts_with("```html")
            || trimmed.starts_with("```javascript")
            || trimmed.starts_with("```")
        {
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
            let cells: Vec<&str> = trimmed
                .split('|')
                .map(|s| s.trim())
                .filter(|s| !s.is_empty())
                .collect();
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

/// Serve documentation pages
#[get("/docs/{name}")]
pub async fn serve_docs(req: HttpRequest) -> impl Responder {
    let name: PathBuf = req.match_info().query("name").parse().unwrap();
    let skill_name = name.to_string_lossy();

    if let Some(content) = get_skill_content(&skill_name) {
        let html_content = parse_markdown(content);
        return HttpResponse::Ok()
            .content_type("text/html")
            .body(html_content);
    }

    HttpResponse::NotFound().body("Documentation not found")
}

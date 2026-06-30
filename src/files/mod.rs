// Embedded vendor files
pub static TACHYONS_CSS: &[u8] = include_bytes!("../../vendor/tachyons.css");
pub static FIXI_JS: &[u8] = include_bytes!("../../vendor/the-fixi-project@0.1.1.min.js");

// Embedded skill files
pub static FIXI_SKILL: &str = include_str!("../../.vibe/skills/fixi/skill.md");
pub static MOXI_SKILL: &str = include_str!("../../.vibe/skills/moxi/skill.md");
pub static PAXI_SKILL: &str = include_str!("../../.vibe/skills/paxi/skill.md");
pub static SSEXI_SKILL: &str = include_str!("../../.vibe/skills/ssexi/skill.md");
pub static REXI_SKILL: &str = include_str!("../../.vibe/skills/rexi/skill.md");

/// File information for display
pub struct FileInfo {
    pub name: &'static str,
    pub path: &'static str,
    pub size: usize,
}

/// Vendor files available for download
pub const VENDOR_FILES: &[FileInfo] = &[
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

/// Skill documentation files
pub const SKILL_FILES: &[FileInfo] = &[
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

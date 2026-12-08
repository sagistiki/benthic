//! The agent skill, inside the tool so `init` works offline: a copy of `skills/benthic`, kept
//! equal to it by the tests.

/// Each file of the skill: its path under `.claude/skills/benthic/`, and its text.
pub const FILES: &[(&str, &str)] = &[
    ("SKILL.md", include_str!("../skill/SKILL.md")),
    (
        "reference/check.md",
        include_str!("../skill/reference/check.md"),
    ),
    (
        "reference/components.md",
        include_str!("../skill/reference/components.md"),
    ),
    (
        "reference/icons.md",
        include_str!("../skill/reference/icons.md"),
    ),
    (
        "reference/inspection.md",
        include_str!("../skill/reference/inspection.md"),
    ),
    (
        "reference/layout.md",
        include_str!("../skill/reference/layout.md"),
    ),
];

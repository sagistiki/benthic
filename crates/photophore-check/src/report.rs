//! The report: findings, pictures, and JSON written by hand.

use std::path::Path;

use egui::Rect;

/// What kind of thing is wrong.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Kind {
    Contrast,
    HitArea,
    Spacing,
    CutText,
    Overlap,
    NoName,
    /// A modal dialog (a dialog, a sheet, the command palette) is open, but the focus is not
    /// in it.
    DialogFocus,
    /// Something the check could not judge (a screen with no Photophore text).
    Unknown,
}

impl Kind {
    fn name(self) -> &'static str {
        match self {
            Self::Contrast => "contrast",
            Self::HitArea => "hit_area",
            Self::Spacing => "spacing",
            Self::CutText => "cut_text",
            Self::Overlap => "overlap",
            Self::NoName => "no_name",
            Self::DialogFocus => "dialog_focus",
            Self::Unknown => "unknown",
        }
    }
}

/// One thing wrong, where, and in which direction.
#[derive(Clone, Debug, PartialEq)]
pub struct Finding {
    pub kind: Kind,
    pub direction: &'static str,
    pub rect: Rect,
    pub message: String,
}

/// What the check found, and what the screen looked like.
#[derive(Default)]
pub struct Report {
    pub findings: Vec<Finding>,
    pub pictures: Vec<(&'static str, image::RgbaImage)>,
}

fn escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

impl Report {
    /// Nothing wrong was found, and everything could be judged.
    pub fn is_clean(&self) -> bool {
        self.findings.is_empty()
    }

    pub(crate) fn sort(&mut self) {
        self.findings.sort_by(|a, b| {
            (
                a.direction,
                a.kind,
                a.rect.top() as i64,
                a.rect.left() as i64,
                &a.message,
            )
                .cmp(&(
                    b.direction,
                    b.kind,
                    b.rect.top() as i64,
                    b.rect.left() as i64,
                    &b.message,
                ))
        });
    }

    /// The findings as JSON: `{"clean": bool, "findings": [{"kind", "direction", "rect": [x, y, w, h] or null, "message"}]}`.
    pub fn json(&self) -> String {
        let items: Vec<String> = self
            .findings
            .iter()
            .map(|f| {
                // (A rect that is not a place, as for the whole screen, is written as null.)
                let rect = [f.rect.left(), f.rect.top(), f.rect.width(), f.rect.height()];
                let rect = if rect.iter().all(|v| v.is_finite()) {
                    format!(
                        "[{:.1},{:.1},{:.1},{:.1}]",
                        rect[0], rect[1], rect[2], rect[3]
                    )
                } else {
                    "null".to_owned()
                };
                format!(
                    "{{\"kind\":\"{}\",\"direction\":\"{}\",\"rect\":{rect},\"message\":\"{}\"}}",
                    f.kind.name(),
                    f.direction,
                    escape(&f.message)
                )
            })
            .collect();
        format!(
            "{{\"clean\":{},\"findings\":[{}]}}",
            self.is_clean(),
            items.join(",")
        )
    }

    /// Writes `report.json` and a picture per direction (`ltr.png`, `rtl.png`) into `dir`.
    pub fn write(&self, dir: &Path) -> std::io::Result<()> {
        std::fs::create_dir_all(dir)?;
        std::fs::write(dir.join("report.json"), self.json())?;
        for (name, picture) in &self.pictures {
            picture
                .save(dir.join(format!("{name}.png")))
                .map_err(std::io::Error::other)?;
        }
        Ok(())
    }
}

use std::collections::BTreeSet;
use std::io::{self, Write};

#[derive(Default)]
pub(crate) struct Report {
    pub(crate) windows_build: u32,
    pub(crate) installed: BTreeSet<String>,
    pub(crate) startup: BTreeSet<(String, &'static str)>,
    pub(crate) warnings: BTreeSet<&'static str>,
}

impl Report {
    pub(crate) fn write_to(&self, out: &mut impl Write, summary: bool) -> io::Result<()> {
        writeln!(out, "Windows 11 build {}", self.windows_build)?;
        writeln!(
            out,
            "Registered desktop app names: {}",
            self.installed.len()
        )?;
        writeln!(out, "Startup entries: {}", self.startup.len())?;
        if !summary {
            for name in &self.installed {
                writeln!(out, "  App: {}", safe_text(name))?;
            }
            for (name, source) in &self.startup {
                writeln!(out, "  Startup ({source}): {}", safe_text(name))?;
            }
        }
        writeln!(
            out,
            "Sources with incomplete reads: {}",
            self.warnings.len()
        )?;
        for source in &self.warnings {
            writeln!(out, "  Warning: could not fully read {source}")?;
        }
        Ok(())
    }
}

fn safe_text(text: &str) -> String {
    // Registry strings and filenames are untrusted; do not emit terminal controls.
    text.chars()
        .map(|ch| match ch {
            '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}' => '\u{fffd}',
            ch if ch.is_control() => '\u{fffd}',
            ch => ch,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn summary_does_not_expose_app_and_startup_names() {
        let mut report = Report {
            windows_build: 26100,
            ..Report::default()
        };
        report.installed.insert("Private app".into());
        report.startup.insert(("Private startup".into(), "user"));
        report.warnings.insert("user");
        let mut out = Vec::new();
        report.write_to(&mut out, true).unwrap();
        let text = String::from_utf8(out).unwrap();
        assert!(text.contains("Registered desktop app names: 1"));
        assert!(text.contains("Startup entries: 1"));
        assert!(text.contains("Warning:"));
        assert!(!text.contains("Private"));
    }

    #[test]
    fn neutralizes_terminal_control_and_direction_override() {
        assert_eq!(safe_text("Test\u{1b}\n\u{202e}end"), "Test���end");
    }
}

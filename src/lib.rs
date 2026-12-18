//! Shared, read-only WinTidy inventory.
#[cfg(windows)]
mod report;
#[cfg(windows)]
mod windows;

use std::io::{self, Write};

/// Write a local Windows 11 inventory without modifying the system.
pub fn scan(summary: bool, out: &mut impl Write) -> io::Result<()> {
    #[cfg(windows)]
    {
        windows::scan()?.write_to(out, summary)
    }
    #[cfg(not(windows))]
    {
        let _ = (summary, out);
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "Scanning requires Windows 11.",
        ))
    }
}

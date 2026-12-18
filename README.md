# WinTidy

WinTidy is a planned Windows 11 cleanup utility written entirely in Rust. It will show what runs at startup and which optional apps are installed, then let you decide what to change. It is not a one-click debloater.

**Status:** Design only. There is no executable or release yet. Performance targets below have not been measured.

## First release: scan, review, apply

1. **Scan on demand.** Detect the Windows 11 build and list installed apps and startup entries. Scanning is read-only and does not request administrator access.
2. **Review.** Classify entries as **Optional**, **Review first**, or **System-managed**, with a plain-English reason for each classification. Treat unknown entries as **Review first**. Nothing is selected by default.
3. **Apply.** Preview the exact changes and apply only those the user confirms. Disable supported startup items without deleting them. For optional apps, use supported Windows or vendor uninstall flows rather than deleting files directly. Log the outcome locally. Offer undo for supported startup changes and reinstall guidance for removed apps where available.

## Keep it light

- Native Windows UI in Rust, without a WebView, polling, resident service, or startup task. Closing the window exits the app.
- Keep the scanner separate from the UI and the change executor. Scan only on demand; request elevation only for a confirmed operation that needs it.
- **Initial targets:** under **30 MB idle working set** and **near-zero idle CPU**. On Windows 11, record the test machine and OS build, idle CPU averaged over 60 seconds, idle and peak working set, and scan time across repeated runs. Publish measured values with the demo, not just the targets.

## Safety boundaries

Never disable security protections or Windows Update, remove system-managed components, or override device policies. No forced registry cleanup, automatic bulk removal, or silent changes. Test read-only behavior and demonstrate disabling and restoring one harmless startup entry in a disposable Windows 11 VM before distributing a build.

## Later, if the measurements justify it

Consider optional power profiles, read-only memory compression status, Windows Update settings that preserve security updates, and controls for background update download bandwidth. Do not promise faster internet or performance gains that have not been measured.

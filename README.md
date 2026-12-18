# WinTidy

**Know what runs on your PC. Choose what changes.**

WinTidy is a planned Windows 11 cleanup utility built entirely in Rust with a native Windows interface. It aims to make startup entries and optional apps easier to understand, without a blanket “debloat” button.

> **Project status: Design stage.** There is no downloadable build yet. Performance targets are not benchmark results.

## How it will work

| Step | What you can do |
| --- | --- |
| **Scan** | See your Windows 11 build, installed apps, and startup entries. Scanning is on demand, read-only, and does not need administrator access. |
| **Review** | See each entry marked **Optional**, **Review first**, or **System-managed**, with a reason. Unknown items are marked **Review first**. Nothing is selected by default. |
| **Apply** | Preview and confirm exactly what changes. Disable supported startup entries or use the official uninstaller for an optional app. WinTidy will keep a local change log. |

WinTidy will protect system-managed components, Windows Update, security protections, and device policies. It will offer undo for supported startup changes and reinstall guidance where available, not promise that every removal can be reversed.

## Performance goals

- **Under 30 MB idle working set** and **near-zero idle CPU** are the initial targets.
- No embedded browser, background service, polling, or launch-at-startup behavior. Closing the window exits the app.
- Publish the Windows build, test hardware, 60-second idle CPU average, idle and peak RAM, and scan times from repeated runs.

## Roadmap

1. Build the read-only scanner and native interface.
2. Add reviewed changes and demonstrate disabling and restoring one harmless startup entry in a disposable Windows 11 VM before distributing a build.
3. Consider optional power profiles, memory compression status, and Windows Update bandwidth settings. Security updates will stay enabled.

## License

[MIT](LICENSE)

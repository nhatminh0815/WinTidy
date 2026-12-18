# WinTidy

**Know what runs on your PC. Choose what changes.**

WinTidy is a planned Windows 11 cleanup utility built entirely in Rust with a native Windows interface. It aims to make startup entries and optional apps easier to understand, without a blanket “debloat” button.

> **Project status: Read-only desktop and CLI prototypes.** There is no published installer or cleanup capability yet.

## Run the prototype

With Rustup installed on Windows 11, build the release, then open the native window:

```powershell
cargo build --release --locked
.\target\release\wintidy-ui.exe
```

Click **Scan** to see registered apps and startup entries. The window opens without scanning, runs inventory only when asked, and exits when closed. For a terminal-only summary, use `.\target\release\wintidy.exe scan --summary`; omit `--summary` to print the locally detected names. WinTidy reads desktop-app uninstall registrations, common Run/RunOnce keys, and conventional Startup folders. It does not execute startup commands, open shortcuts, inspect app sizes, discover Microsoft Store packages or scheduled tasks, or label anything safe to remove. Access errors are reported as partial coverage. Some redirected Startup folders may not be included.

Run `cargo test --locked` to check CLI behavior and report formatting. Actual inventory scanning requires Windows 11; GitHub's Windows Server runner can build and test the CLI but does not replace that smoke test.

## How it will work

| Step | What you can do |
| --- | --- |
| **Scan** | See your Windows 11 build, installed apps, and startup entries. Scanning is on demand, read-only, and does not need administrator access. |
| **Review** | See each entry marked **Optional**, **Review first**, or **System-managed**, with a reason. Unknown items are marked **Review first**. Nothing is selected by default. |
| **Apply** | Preview and confirm exactly what changes. Disable supported startup entries or use the official uninstaller for an optional app. WinTidy will keep a local change log. |

WinTidy will protect system-managed components, Windows Update, security protections, and device policies. It will offer undo for supported startup changes and reinstall guidance where available, not promise that every removal can be reversed.

## Low-end laptops and faster sign-in

WinTidy is designed for Windows 11 laptops with limited CPU power, memory, or slower storage. Open the app without starting a scan; perform inventory only when the user asks. Keep the interface native and responsive, with no background service or startup task. The first low-end validation target is a Windows 11-supported machine or VM with 4 GB of RAM and two CPU cores. A VM can test limited resources, but real low-end hardware is needed to validate responsiveness and storage effects.

The startup feature will focus on **time from sign-in until the desktop is responsive**, not firmware boot time. Show startup entries and explain their purpose when known. Show measured impact only where Windows provides trustworthy data; otherwise show **Unknown**. Offer to disable only supported optional entries after a preview and confirmation, with a way to restore them. WinTidy will not disable drivers, system services, Windows Update, security protections, or device policies, and will not promise a speedup.

[How Windows reports startup-app impact](https://support.microsoft.com/en-us/windows/experience/startup-boot/configure-startup-applications-in-windows)

## Performance goals

- **Under 30 MB idle working set** and **near-zero idle CPU** are the initial targets.
- No embedded browser, background service, polling, or launch-at-startup behavior. Closing the window exits the app.
- Publish the Windows build, test hardware, 60-second idle CPU average, idle and peak RAM, and scan times from repeated runs. See the [scanner baseline](docs/benchmarks.md).

## Roadmap

1. Build and verify the read-only scanner and native interface (prototype available).
2. Add startup review and reversible changes for supported optional entries. Verify on a Windows 11 VM, then measure on a low-end laptop before claiming an improvement.
3. Consider optional power profiles, memory compression status, and Windows Update bandwidth settings. Security updates will stay enabled.

## License

[MIT](LICENSE)

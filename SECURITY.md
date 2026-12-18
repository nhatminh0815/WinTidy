# Security Policy

## Reporting a vulnerability

Please use [GitHub private vulnerability reporting](https://github.com/nhatminh0815/WinTidy/security/advisories/new). Do not open a public issue or post credentials, private logs, or personal data. Include the affected commit or release, Windows build if relevant, what you observed, and the potential impact. Redact sensitive details. The maintainer will review reports privately and coordinate disclosure when appropriate.

## Supported versions and scope

WinTidy is in development and has no released or supported binaries. Reports about the default branch are welcome, including issues in GitHub Actions, dependencies, and release integrity. As the Windows utility is implemented, reports may also cover the app's scanning, startup management, and optional uninstall flows.

## What the app must protect

WinTidy is planned as an on-demand, local Windows 11 utility. Installed application metadata and startup entries must be treated as untrusted input. The scanner must be read-only and unprivileged. Any change must match a user-approved preview, and elevation should be requested only for an approved operation that needs it. The app must not disable Windows Update or security protections, override device policy, or transmit local inventory without consent. These are design requirements, not claims about an existing release.

Report issues such as unapproved system changes, unintended elevation, accidental disclosure of local information, or a compromise of build or release integrity. Use the regular issue tracker for non-security bugs and feature requests.

# Security Policy

## Scope & Architecture

PosterMaker is an offline desktop application (`postermaker.exe`) and CLI tool (`postermaker-cli.exe`) for splitting images into printable poster sheets (PDF and PNG).

- **Local-only processing:** All image decoding, layout math, rendering, and PDF/PNG export run locally inside `poster-core`. PosterMaker makes no network requests and collects no telemetry or crash reports.
- **Unprivileged execution:** Both the Tauri desktop app and CLI run in the current user's standard session without elevated privileges or background services.
- **Tauri IPC boundary:** The React frontend (`ui/`) communicates with the Rust backend (`src-tauri/`) through explicit Tauri commands and `@tauri-apps/plugin-dialog` file pickers (`core:default`, `core:window:allow-set-title`, `dialog:default`).

## Reporting a Vulnerability

Please **do not** report security vulnerabilities in public GitHub issues or pull requests.

1. Use **GitHub Private Vulnerability Reporting** under the repository's **Security -> Advisories** tab (`https://github.com/hiez1337/postermaker/security/advisories/new`).
2. Include the PosterMaker version, OS version, reproduction steps or a sample input file, and estimated impact.
3. Expect an initial acknowledgement within 7 days and coordinated disclosure once a fix is ready.

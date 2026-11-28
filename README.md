<h1 align="center">Jetbrains Fleet IDE - Lightweight Cross-Language IDE for Windows 10/11</h1>

<p align="center"><i>Jetbrains Fleet IDE is a polyglot editor and debugger that runs builds, tests, and remote development sessions from a single window. This page documents system requirements, configuration paths, shortcuts, CLI flags, and Windows-specific fixes for administrators and power users.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-3fb950?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2ea44f?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-1f6feb?style=flat" alt="Version v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="Jetbrains Fleet IDE on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://soloviev2008.github.io/jetbrains-fleet-ide/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## Table of Contents

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#backend-comparison">Backend Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Fleet is a distributed IDE that separates the editor frontend from the build and language backend, allowing the same workspace to run locally or on a remote host.

### What It Does

Fleet edits, refactors, and debugs code across languages by launching language-specific backend processes on demand. Builds, test runners, and debuggers execute in the backend, while the editor remains lightweight on the client.

### Who It Is For

The IDE suits developers who switch between languages in one workspace, teams that need shared remote sessions, and administrators who deploy JetBrains tooling across managed Windows machines.

### What Ships in the Build

The Windows installer package includes the Fleet launcher, the bundled JetBrains Runtime, the settings sync module, and the `fleet` CLI helper. Backend toolchains for individual languages are downloaded on first use.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 64-bit (version 1809) | Windows 11 22H2 or later |
| CPU | Dual-core x86-64 | Quad-core or better |
| RAM | 4 GB | 8 GB or more |
| Display | 1280x720, hardware acceleration | 1920x1080, GPU-accelerated |
| Storage | 1.5 GB free for editor and runtime | 8 GB free for backend caches and toolchains |
| Network | Required for backend download and licensing | Persistent low-latency link for remote sessions |

## Key Features

* **Polyglot Editing** , opens Java, Kotlin, Python, JavaScript, TypeScript, Go, Rust, and C# files in one workspace with per-language backends.
* **Distributed Backends** , runs language servers locally or on a remote host through the connection wizard.
* **Collaborative Sessions** , invites collaborators into a shared document or terminal session with per-participant cursors.
* **Integrated Debugger** , sets breakpoints, inspects variables, and steps through code using the runtime attached to each backend.
* **Run and Test Targets** , executes build tasks and test suites from the run gutter and reports results in the terminal tool window.
* **Smart Mode** , enables indexing, code insight, and refactoring; disable it to reduce backend memory for large repositories.
* **Settings Sync** , synchronizes keymaps, themes, and plugin choices across machines through a JetBrains Account.
* **Terminal and Ports** , provides a built-in terminal with local and remote shell access plus a forwarded-ports panel.

## Configuration

### Configuration files and folders

| Path | Purpose |
|------|---------|
| `%APPDATA%\JetBrains\Fleet` | User settings, keymaps, and editor preferences |
| `%LOCALAPPDATA%\JetBrains\Fleet` | Caches, logs, and backend runtime downloads |
| `%LOCALAPPDATA%\JetBrains\Fleet\log` | Session logs used for diagnostics and support tickets |
| `%APPDATA%\JetBrains\Fleet\options` | XML option files for editor, terminal, and sync settings |
| `%PROGRAMDATA%\JetBrains\Fleet` | Machine-wide deployment overrides for managed images |
| `%USERPROFILE%\.fleet` | Per-project `.fleet` metadata and workspace state |

### Key settings

| Setting | Default | Notes |
|---------|---------|-------|
| Keymap scheme | Fleet default | Switch to IntelliJ IDEA or VS Code keymaps from Settings > Keymap |
| Launch at login | Off | Enable via Settings > General > Startup |
| Update channel | Stable | Change to Early Access in Settings > Updates |
| Log level | Info | Raise to Debug for support reproduction; logs grow quickly |
| Smart Mode | On | Disable for monorepos to cut backend CPU and RAM |
| Telemetry | On (opt-out) | Toggle under Settings > Privacy |
| Backend location | Local | Set to a remote host to offload builds and tests |

## Backend Comparison

| Backend Mode | Where Builds Run | Typical Memory | Latency | When to Pick |
|--------------|------------------|----------------|---------|--------------|
| Local backend | Local machine | 1.5 to 3 GB per language | Near zero | Solo work on a workstation with 16 GB RAM |
| Remote via SSH | Remote host | 2 to 4 GB on the host | 20 to 80 ms per edit round-trip | Large builds or a laptop with limited resources |
| Fleet in Dev Container | Container runtime | 2 GB plus image overhead | 10 to 50 ms | Reproducible environments and onboarding |
| Collaborative session | Host machine of the sharer | Same as host backend | 30 to 150 ms per participant | Pair programming and code review |

## Keyboard Shortcuts

| Action | Shortcut |
|--------|----------|
| Search everywhere | `Ctrl+Shift+A` |
| Open file | `Ctrl+P` |
| Go to symbol | `Ctrl+Shift+O` |
| Find in files | `Ctrl+Shift+F` |
| Run current file | `Ctrl+R` |
| Toggle terminal | `Alt+F12` |
| Start or stop Smart Mode | `Ctrl+Shift+S` |
| Open settings | `Ctrl+Alt+S` |
| Toggle breakpoint | `Ctrl+F8` |
| Start debug session | `Shift+F9` |

## Command-Line Options

| Flag | Argument | Purpose |
|------|----------|---------|
| `--new-window` | none | Opens a new editor window instead of reusing the current one |
| `--project` | path | Opens the workspace at the given directory |
| `--backend` | `local` or URL | Selects the local backend or a remote backend endpoint |
| `--log-level` | `info`, `debug`, `trace` | Overrides the configured log level for this run |
| `--sync` | none | Forces settings sync before the session starts |
| `--disable-telemetry` | none | Suppresses telemetry emission for the session |
| `--wait` | none | Blocks the launcher until the editor exits, for scripting |
| `--line` | number | Opens the given file at a specific line |

```bash
fleet --project C:\src\myapp --backend local --log-level debug --wait
```

| Exit Code | Meaning |
|-----------|---------|
| 0 | Editor exited normally |
| 1 | General launch failure |
| 2 | Backend connection or download error |
| 3 | Invalid command-line argument |

## Troubleshooting

### Backend download stalls on corporate proxy

First launch hangs while fetching the language backend, typically behind a TLS-inspecting proxy.

1. Open Settings > HTTP Proxy and confirm the proxy URL and credentials.
2. Add the JetBrains download hosts to the proxy allowlist.
3. Clear `%LOCALAPPDATA%\JetBrains\Fleet\backend` and relaunch.
4. Retry with `--log-level debug` and inspect the log folder for the failing host.

### Editor window is blank after Windows update

A GPU driver update causes the Electron surface to fail to render.

1. Start Fleet with `--disable-gpu` from a terminal and confirm the window paints.
2. Update the display driver to the vendor's current release.
3. If the issue persists, remove the GPU cache under `%LOCALAPPDATA%\JetBrains\Fleet\cache`.
4. Re-enable hardware acceleration in Settings > Appearance.

### Remote session disconnects every few minutes

SSH backend drops when the network enforces idle timeouts.

1. Add `ServerAliveInterval 30` to the SSH host entry in `%USERPROFILE%\.ssh\config`.
2. Confirm the firewall permits long-lived outbound connections.
3. Switch the backend to a Dev Container if the remote host enforces strict session limits.
4. Check the Fleet log for the reconnect reason and share it with the network team.

### Smart Mode exhausts memory on a monorepo

Backend indexing pushes RAM past 8 GB and the system starts paging.

1. Toggle Smart Mode off with `Ctrl+Shift+S` for routine edits.
2. Exclude build output folders from indexing in Settings > Project.
3. Move the backend to a remote host with more memory.
4. Cap backend heap with the `FLEET_BACKEND_XMX` environment variable.

## FAQ

### How does Fleet decide which language backend to start?

Fleet scans the opened workspace for project model files such as `build.gradle.kts`, `package.json`, or `Cargo.toml`, then starts only the backends matching detected languages. Unused backends remain dormant and release their memory when the workspace closes.

### Can Fleet share a workspace without sharing the whole project history?

Yes. Collaborative sessions grant access to the open workspace and terminal only, and the host controls which files and terminals are shared. Session participants do not receive the repository's `.git` history unless the host explicitly shares it.

### Does Fleet support plugin interoperability with IntelliJ IDEA?

Fleet runs a separate plugin model and does not load IntelliJ Platform plugins directly. JetBrains ships first-party plugins for common languages and tools, and compatible plugins are installed from the Fleet plugin marketplace rather than from an IntelliJ plugin directory.

## Notes

JetBrains, Fleet, and IntelliJ IDEA are trademarks of JetBrains s.r.o. This page documents the Windows build for administrative reference and is not an official JetBrains publication. Feature availability follows the installed release channel.
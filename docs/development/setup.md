# Development Setup

Reproducible Windows development environment for Desktop Canvas.
Verified during Phase 0 on 2026-12-13.

## Supported environment

- OS: **Windows 11 (x64)**. Minimum supported version: Windows 11.
  Windows 10 is untested and therefore not claimed as supported.
- Hardware assumption: 4+ core CPU, 8 GB RAM, 1280x720+ display.
- Phase 0 machine: AMD Ryzen AI 7 450 (8C/16T), 13.7 GB RAM,
  single 1280x800 display. Multi-monitor and mixed-DPI testing is deferred.

## Verified toolchain

| Tool             | Version                                          | Purpose                   |
| ---------------- | ------------------------------------------------ | ------------------------- |
| Windows          | 11 (NT 10.0.26300) x64                           | Host OS                   |
| Rust / Cargo     | 1.100.1, stable-x86_64-pc-windows-msvc           | Native backend            |
| Node.js          | v24.21.0                                         | Frontend tooling          |
| npm              | 12.0.2                                           | Package manager fallback  |
| pnpm             | 12.26.0 (via Corepack)                           | Workspace package manager |
| Git              | 2.55.0.windows.5                                 | Source control            |
| Visual Studio    | Community 2022 (MSVC C++ workload + Windows SDK) | Native compiler/linker    |
| WebView2 Runtime | 158.0.4370.61                                    | Tauri webview on Windows  |
| Tauri            | 2.x (`@tauri-apps/cli`)                          | Desktop shell             |
| RustRover        | 2026.3.2                                         | Rust IDE                  |
| WebStorm         | 2026.2.2                                         | Frontend IDE              |

## Version checks

```powershell
rustc --version
cargo --version
node --version
pnpm --version
git --version
pnpm tauri info
```

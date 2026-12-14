# Discord Rust

Source for the desktop performance work and installer support code.

- [`desktop/`](desktop) contains the adaptive frame watchdog, Windows working-set helper, and a source patch for the chat rendering changes.
- [`installer/`](installer) contains the installer’s checksum and temporary disk-space packages.

The Rust and Go modules can be tested independently. This repository contains source components and does not produce a client installer.

```powershell
cargo test --locked --manifest-path desktop/Cargo.toml
Push-Location installer
go test ./...
Pop-Location
```

## Source and licenses

The desktop sources come from the local optimized revision `874b29c`, based on `d4ea59d`. `desktop/rendering.patch` records changes to message accessories, rows, headers, frames, and notifications from that revision. The patch is kept for review and is outside the standalone Cargo build.

The desktop source retains the [EUPL 1.2 license](desktop/LICENSE) and its upstream attribution to the Sunbird contributors. The installer packages come from local revision `9bd8b47` and retain the [MIT license and Arthur Simin’s copyright notice](installer/LICENSE).

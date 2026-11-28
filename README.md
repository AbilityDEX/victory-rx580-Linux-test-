# SimLauncher Core (Source Code)

Rust workspace for `SimLauncherCore.exe`, licensed under **GNU GPL-3.0-or-later** (see [LICENSE](LICENSE)).

## Build Requirements

- Windows 10/11 (x86_64)
- Rust toolchain specified in [rust-toolchain.toml](rust-toolchain.toml) (`stable`, edition 2024)
- MSVC C++ build tools (`link.exe`)

## Build Release Binary

```powershell
cargo build --release
Copy-Item .\target\release\victory.exe ..\bin\SimLauncherCore.exe -Force
```

## Run Tests

```powershell
cargo test -p victory-loader --lib resolution
cargo test -p victory-gpu --lib igpu_fg::tests
cargo test -p victory-gpu --lib panel::tests
cargo test -p victory-hle --lib lifecycle
```

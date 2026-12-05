# Rebuilding the five-edition test candidate

Use the exact commit given in the candidate archive's SOURCE-INFO.txt.
This is a test-only build, not a publication recipe or legal authorization.
The canonical CI recipe is the BuildRecipe URL in SOURCE-INFO.txt at that
exact commit. The maintained recipe on main is .github/workflows/build.yml;
older releases and candidates retain their original workflow paths. The installer and runtime Cargo.lock files must remain unchanged.
Build inputs must not include game media, Microsoft updater binaries or
private owner-only embedded data.

## Environment

Use Windows with the x86 MSVC Rust target and linker, Git, PowerShell and
Python 3. Use the Rust version recorded in SOURCE-INFO.txt (additional toolchain
and runner metadata are recorded in the CI log).
In a clean checkout, select the recorded commit, then enter CrimsonSkiesFix/
within the repository. The command below assumes PowerShell.

```powershell
$env:CRIMSONSKIESFIX_COMMIT = (git rev-parse HEAD).Trim()
$env:CRIMSONSKIESFIX_BUILD_COMMIT = $env:CRIMSONSKIESFIX_COMMIT
$env:RUSTFLAGS = '-C target-feature=+crt-static'
rustup target add i686-pc-windows-msvc
python installer/tools/package_sdl3_x86.py sdl3-build
$env:CRIMSONSKIESFIX_SDL3_DLL = (Resolve-Path sdl3-build/SDL3.dll).Path
$env:CRIMSONSKIESFIX_SDL3_SHA256 = (Get-FileHash $env:CRIMSONSKIESFIX_SDL3_DLL -Algorithm SHA256).Hash.ToLowerInvariant()
cargo metadata --locked --format-version 1 --filter-platform i686-pc-windows-msvc --manifest-path runtime-unified/Cargo.toml --features sdl3-probe | Set-Content -Encoding utf8 runtime-meta.json
cargo metadata --locked --format-version 1 --filter-platform i686-pc-windows-msvc --manifest-path installer/Cargo.toml --features sdl3-probe-install | Set-Content -Encoding utf8 installer-meta.json
python installer/tools/collect_dependency_notices.py --metadata runtime-meta.json installer-meta.json --output THIRD-PARTY-NOTICES.txt
$env:CRIMSONSKIESFIX_NOTICES_FILE = (Resolve-Path THIRD-PARTY-NOTICES.txt).Path
cargo build --locked --manifest-path runtime-unified/Cargo.toml --features sdl3-probe --release --target i686-pc-windows-msvc
$env:CRIMSONSKIESFIX_BUNDLED_DLL = (Resolve-Path runtime-unified/target/i686-pc-windows-msvc/release/fix.dll).Path
cargo build --locked --manifest-path installer/Cargo.toml --features sdl3-probe-install --release --target i686-pc-windows-msvc
git diff --exit-code -- installer/Cargo.lock runtime-unified/Cargo.lock
```

Stop on any error; never substitute other dependency revisions. Run the tests,
PE checks and package validation in the exact CI recipe. The output is
installer/target/i686-pc-windows-msvc/release/CrimsonSkiesFix.exe.
The Git dependency is pinned by both manifest and lockfile, additionally
retained at dependency/crimsonskiesfix-1.1 in the unsafedisk repository.
The current CI records toolchain identity, but the full compiler, linker,
Windows SDK and runner environment are not pinned for bit-identical builds.

Before any public release, arrange durable access to the actual corresponding
source and build scripts, including applicable third-party sources and notices.
The test package's references and generated notices do not by themselves
complete that review.

## Frozen controls artwork (dev.15 onward)

The generated assets are tracked under `CrimsonSkiesFix/assets/controls/` at repository root. `controls-art.pack` must be exactly 1824417 bytes, SHA-256 `04d9d242b0bb6b0f4de14b39adb37e368deb24351649ede2745490830e154aba`. It contains three 1600x840 BGRA images. Run `python tools/append_controls_art.py --verify-pack assets/controls/controls-art.pack` from CrimsonSkiesFix/. Set `$env:CRIMSONSKIESFIX_REQUIRE_CONTROLS_ART = '1'` before building runtime for a complete candidate. The runtime embeds the exact bytes; no post-build overlay is required. Verify final EXE with `python tools/append_controls_art.py --verify-embedded installer/target/i686-pc-windows-msvc/release/CrimsonSkiesFix.exe assets/controls/controls-art.pack`. CI refuses to compile if the approved pack is missing or does not match the frozen SHA-256. Source inputs and generation script accompany the pack. Original game textures are read at runtime and never committed.

# Contributing to VNexus

Contributions are welcome. Please open an issue first for larger changes so the approach can
be discussed.

1. Fork the repository and create a branch from your intended pull request base.
2. Keep TypeScript and Rust source files under `src` and `src-tauri/src` at 800 lines or fewer.
3. Run `bun run check` and make sure it passes.
4. Open a pull request that describes what changed and why.

## Prerequisites

- Windows 10 or 11
- [Rust](https://rustup.rs) stable with `rustfmt` and Clippy
- [Bun](https://bun.sh)
- [Node.js](https://nodejs.org) 22.22.2 or newer in the 22.x series, as used by CI
- The [Tauri prerequisites for Windows](https://tauri.app/start/prerequisites/): Microsoft
  C++ Build Tools and WebView2

## Development

```bash
git clone https://github.com/KidiXDev/vnexus-rs.git
cd vnexus-rs
bun install --frozen-lockfile
bun run tauri dev
```

`bun run dev` starts only the frontend in a browser, without the Rust backend.

## Production build

```bash
bun run tauri build
```

The NSIS installer is written to `src-tauri/target/release/bundle/nsis/`.

## Checks

```bash
bun run check
```

It runs TypeScript checks, oxlint, Knip, jscpd, the 800-line source file limit, Vitest, Rust formatting
checks, Clippy, Rust tests, and a frontend production build. The [CI workflow](.github/workflows/ci.yml)
runs these checks on pushes to `main` and `dev` and on pull requests targeting either branch. The Rust
checks run only when `src-tauri/` changed, and the VNexus Play build only when `mobile/vnexus-play/`
changed. Pushes to `main` always run everything.

- `bun run knip` checks the desktop app on its own. Dependency and import issues fail the check.
  Unused files, exports, and types are reported as warnings outside the shadcn components.
- `bun run lint:tailwind` gives canonical Tailwind class and theme-scale suggestions.
  `bun run lint` also reports these as warnings, including in the shadcn components.
- `bun run jscpd` reports duplication in the desktop app's TypeScript and Rust source.
  Duplicate blocks are reported in CI without failing the build.

## Releases

Pushing a `v*` tag on a commit in `main` builds and publishes a release. You can push the tag
right after merging: the release builds while CI runs, and is published only if CI passes on that
commit. If CI fails, the release stays a draft.

Releases are signed for in-app updates. Generate a Tauri signing key with
`bun run tauri signer generate -w <private-key-path>`. Store the public key contents as the GitHub
Actions variable `TAURI_UPDATER_PUBLIC_KEY`, and the private key contents and its password as the
Actions secrets `TAURI_SIGNING_PRIVATE_KEY` and `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`. Keep a secure
backup of the signing key. Installed copies use the same public key to verify future installers.
Local builds can still be built without signing.

## Tech stack

| Layer | Technologies |
| --- | --- |
| Desktop shell | [Tauri 2](https://tauri.app) |
| Frontend | React 19, TypeScript, Vite, Tailwind CSS 4, shadcn/ui on Base UI, TanStack Query and Virtual, Zustand |
| Backend | Rust, SQLite (rusqlite with FTS5 search), reqwest, Win32 APIs |
| Tooling | Bun, oxlint, oxfmt, Vitest, Clippy |

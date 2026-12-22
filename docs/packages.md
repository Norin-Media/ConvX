# Package management

The Windows x64 setup includes the application and license collection. On first launch, select the groups you need or choose Later. The gear opens the same manager. Every download requires a user action. Using the desktop offline with installed engines makes no catalog requests.

ConvX resolves the whole queue before starting. If a selected conversion requires another package, approve the download to resume the queue, or continue with locally available conversions. Pending files remain in the queue. The queue is in memory. Interrupted downloads survive a restart.

Packages are stored under the per-user Tauri local data directory in packages/PLATFORM. Each package has a receipt and a versioned folder. A lock coordinates installation, removal and conversion. Bundled engines in the offline edition remain part of the application. To remove those, remove the offline copy.

## Verification

The client ships with a signed catalog and a pinned Ed25519 verification key. Check for updates explicitly downloads the current signed catalog from [ConvX-Engines](https://github.com/Norin-Media/ConvX-Engines). The client rejects invalid signatures, mismatched platforms, revision rollbacks and conflicting checksums. Downloads use HTTPS, byte ranges, expected lengths and SHA-256 before extraction to temporary storage. A receipt is committed after extraction and executable checks.

This signature covers package metadata and hashes. It is separate from Windows Authenticode or Apple notarization.

## Tests

```sh
npm run build
node --test tools/*.test.mjs
cargo test --release --manifest-path src-tauri/Cargo.toml
```

The opt-in Windows test named public_resume contacts GitHub and installs a data converter in a temporary directory. Run it alone with `cargo test --release --manifest-path src-tauri/Cargo.toml -- public_resume --ignored`. The install_local test expects local archives matching the catalog. The smoke test requires staged offline engines.

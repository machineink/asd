# Packaging and releases

One workflow, [`release.yml`](../.github/workflows/release.yml), builds, tests and publishes everything. It follows [akb's pipeline](https://github.com/machineink/akb/blob/main/packaging/README.md).

| Channel | Install | Source |
|---|---|---|
| Homebrew | `brew install machineink/tap/asd` | [`homebrew/`](homebrew) renders `Formula/asd.rb` for [machineink/homebrew-tap](https://github.com/machineink/homebrew-tap) |
| NuGet | `dotnet tool install -g MachineInk.Asd` | [`nuget/`](nuget) |
| NuGet, for applications | `dotnet add package MachineInk.Asd.Native` | [`nuget/`](nuget) |
| npm, for Pi | `pi install npm:@machineink/pi-asd` | [`extensions/pi-asd`](../extensions/pi-asd) |
| GitHub Releases | download an archive | [`scripts/package-release.py`](../scripts/package-release.py) |

## Targets

| Target | Runner | NuGet runtime ID |
|---|---|---|
| `x86_64-unknown-linux-musl` | `ubuntu-24.04` | `linux-x64` |
| `aarch64-unknown-linux-musl` | `ubuntu-24.04-arm` | `linux-arm64` |
| `x86_64-apple-darwin` | `macos-15-intel` | `osx-x64` |
| `aarch64-apple-darwin` | `macos-26` | `osx-arm64` |

Linux binaries are static, so they run on any distribution. There is no Windows build. The web view is built once, and the same files go into all four.

## What is tested before anything is published

[`scripts/install-test.py`](../scripts/install-test.py) takes a mission from plan file to accepted, with the person's steps at a real terminal, and then opens `asd-server`. It runs on every target against:

- the unpacked archive
- the .NET tool, which has `asd` only, installed from a local feed without nuget.org
- the Homebrew formula, installed from the built archives, after `brew style` and `brew audit --strict`

`MachineInk.Asd.Native` is tested by compiling and running the code in its README. The Pi package is tested in a real Pi session, with a scripted model, against the released Linux binary.

## Release contents

| File | What |
|---|---|
| `asd-<version>-<target>.tar.gz` | `asd`, `asd-server`, LICENSE, NOTICE and README. The same binaries always give the same archive |
| `MachineInk.Asd*.nupkg` | A pointer package, one package per platform, and `MachineInk.Asd.Native` |
| `pi-asd-<version>.tgz` | The Pi package |
| `asd-<version>.cdx.json` | Every dependency of both programs and of the web view, in CycloneDX format |
| `SHA256SUMS` | Checksums of all of the above |

Each file has build provenance: `gh attestation verify FILE -R machineink/asd`.

## Set up once

| Secret on machineink/asd | Enables | How to make it |
|---|---|---|
| `NUGET_API_KEY` | Pushing to nuget.org | nuget.org, API keys: *Push new packages and package versions*, pattern `MachineInk.Asd*` |
| `HOMEBREW_TAP_TOKEN` | Committing the formula to the tap | A fine-grained token with *Contents: read and write* on `machineink/homebrew-tap` only |

Without a secret, that channel is skipped with a notice. The release itself needs neither.

npm needs no secret, because it trusts this repository's `release.yml`. An owner of the npm organisation `machineink` sets that up once:

```bash
npm login
scripts/npm-trusted-publishing.sh      # --dry-run shows what it would do
```

Do it within 2 days before the first release, because npm drops a publisher that has not published by then. Without it, only the `publish-npm` job fails.

## Cut a release

1. Rehearse on `main`: `gh workflow run release.yml`. It does everything except publish. The packages are kept as workflow artifacts.
2. Set `version` in the root `Cargo.toml`, in `[workspace.package]` and on the `asd-*` lines, and in `extensions/pi-asd/package.json`. Run `cargo build`, and merge.
3. Tag that commit: `git tag -a v0.1.0 -m "asd 0.1.0" && git push origin v0.1.0`.
4. When it finishes, install from the public channels: `gh workflow run verify-install -f version=0.1.0`.

A tag that does not match `Cargo.toml` stops the run. A version such as `0.2.0-rc.1` is marked as a pre-release and does not go to the Homebrew tap.

If a secret was missing, add it and re-run the skipped job.

## Try the packages locally

```bash
(cd web && npm ci && npm run build) && cargo build --release -p asd -p asd-server
scripts/package-release.py 0.1.0 aarch64-apple-darwin target/release dist
packaging/homebrew/render.sh --url-base "file://$PWD/dist" 0.1.0 dist asd.rb   # needs all four archives
packaging/nuget/pack.sh dist 0.1.0 nupkg                                       # needs all four, and .NET 10
```

macOS binaries are not notarised. Homebrew, NuGet and `curl` downloads run normally. After a browser download, run `xattr -d com.apple.quarantine asd`.

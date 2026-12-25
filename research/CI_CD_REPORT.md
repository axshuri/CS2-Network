# Windows CI and release audit

**2026-12-25 · axshuri/CS2-Network · Windows x64 MSVC**

**Implemented locally. Hosted verification pending.** The public Actions history at review contained three successful Windows runs and no release run. [Run 3](https://github.com/axshuri/CS2-Network/actions/runs/51767229662) tested [198e3fa](https://github.com/axshuri/CS2-Network/commit/198e3fae4c6bb40bcac6c9faba22f7b4ecdeaf3f). No tags or published releases were listed. The existing artifact required authentication to download. No historical failed job was available to reproduce.

## Findings and changes

| Previous behavior | Revised behavior |
|---|---|
| Pushes on all branches, documentation exclusions, moving runner and action tags | Main pushes, PRs into main, dispatch and reusable call. Documentation changes also run because guides ship in the ZIP. Fixed Windows image family and commit-pinned actions. |
| Commit-specific cache and build outputs | Lockfile-keyed Cargo downloads only. Stable Rust and the runner image can still change. |
| Inline packaging included development files and duplicated a loose staging directory | Explicit portable file list, versioned release archive, build identity, inner and outer SHA-256 manifests. |
| Verification loop accepted an empty file and treated every non-EXE name as the archive | Verify exact sets, hashes, PE architecture, ZIP payloads, guide bytes, metadata, lockfile, commit and tag. |
| Stable tags only, download by name, direct release creation | Validate stable and numbered preview tags, download by build output ID, verify the artifact digest, stage in a draft and check all uploaded data before publication. |

## CI/CD architecture

```mermaid
flowchart TD
    A["Main push · PR into main · manual"] --> C["Read-only Windows build"]
    B["Version tag push"] --> C
    C --> D["Check SHA, tag when supplied, SDK and MSVC"]
    D --> E["Offline pipeline tests · Cargo cache · fmt · Clippy · tests · check"]
    E --> F["Locked x64 release build · inspect DLL imports"]
    F --> G["Validate package and run headless startup"]
    G --> H["Actions artifact · 21 days"]
    H --> I{"Successful tag build with artifact ID?"}
    I -->|No| J["No publication"]
    I -->|Yes| K["Separate publisher · contents write"]
    K --> L["Revalidate artifact, commit, tag and draft"]
    L --> M["Upload missing files to matching draft"]
    M --> N["Check names, sizes, digests and tag again"]
    N --> O["Publish stable release or prerelease"]
```

[Windows build](../.github/workflows/windows-build.yml) uses the [Windows Server 2025 image](https://github.com/actions/runner-images/blob/main/images/windows/Windows2025-Readme.md). The hosted image supplies Visual Studio C++ x64 and the Windows SDK. The workflow checks both, requests stable Rust, rustfmt, Clippy and the MSVC target, and compiles bundled SQLite. Static CRT flags and a dumpbin check for common external runtimes reduce packaging risk. Only x86_64-pc-windows-msvc is targeted. The check cannot detect all dynamically loaded DLLs.

Ordinary builds use Cargo's release profile. Download the run artifact **CS2NetworkIntelligence-Windows-x64-N** where N is the attempt. Its archive is **CS2NetworkIntelligence-Windows-x64.zip**. These builds are for testing. No debug package, installer or signing step is configured.

[Tag workflow](../.github/workflows/release.yml) accepts vX.Y.Z with an optional -alpha.N, -beta.N or -rc.N suffix. Use decimal components without leading zeroes, up to 100 characters total. The push filter selects candidate tags. Deleted tags skip the build. The build rejects invalid candidates before Cargo. Manual dispatch on a tag cannot invoke publication. A failing or skipped build, missing ID or failed verification blocks publication. The build and publisher have separate concurrency groups and 75 and 20 minute limits respectively. Logs are available on the Actions run under repository retention settings.

[Distribution.ps1](../.github/ci/Distribution.ps1) creates four downloadable files for a release.

| File | Verification |
|---|---|
| CS2-Network-vX.Y.Z-windows-x64.zip | Includes the actual tag, including any preview suffix. Contains EXE, build metadata, README.txt, USER_GUIDE.md, KNOWN_LIMITATIONS.md and a separate checksum list. |
| CS2NetworkIntelligence.exe | Same executable as in the ZIP. |
| BUILD-INFO.json | Tag-derived release version, Cargo version, channel, commit, compiler, profile, target, lockfile hash and run URL. |
| SHA256SUMS.txt | SHA-256 of the other three downloads. Integrity checks do not provide publisher signatures. |

[Release.ps1](../.github/ci/Release.ps1) uses the GitHub [Releases API](https://docs.github.com/en/rest/releases/releases) for generated notes and draft publication, and the [assets API](https://docs.github.com/en/rest/releases/assets) for uploads. It follows annotated tags to their commit. Existing published versions are refused. A retry can resume a draft only with matching commit, manifest marker, channel and valid uploaded files. Retry the failed publisher with the original artifact before expiry. A rebuild may have different bytes. Inspect any mismatched or incomplete draft manually, including failed upload records. No release or asset is automatically removed. Preview releases are excluded from latest stable selection.

## Local validation

| Check | Result |
|---|---|
| actionlint 1.7.12 on both YAML files | Passed. Reviewed trigger filters, reusable outputs, permissions, conditions, timeouts and artifact paths. All 12 inline run scripts parsed as PowerShell. |
| [Offline contract tests](../.github/ci/Test-Pipeline.ps1) | Passed in Windows PowerShell with a Windows x64 PE fixture (where.exe, never executed) and simulated GitHub responses. Tested CI, stable and RC packaging, preview syntax, invalid tags, wrong commit, corrupt manifest, extra ZIP member, moved tag, interrupted upload, conflicting draft, digest mismatch, resume and published rerun refusal. |
| cargo fmt --all -- --check and locked offline metadata for the Windows target | Passed with the local toolchain and dependency cache. |
| Locked workspace check, Clippy, tests and release build | All four exited 101 because link.exe was unavailable. No new application test result or executable. No dedicated integration test target was found. All-target testing includes future Cargo integration targets. |
| Live service and runner | Pending. Local credentials for dispatch and attachment download were unavailable. The older successful build exercised a different workflow. |

## Repository settings and hosted acceptance

1. Enable Actions, allow GitHub-owned checkout, cache, upload-artifact and download-artifact actions, and provide Windows hosted minutes and artifact storage. Keep the token read-only by default. Allow the publisher to request contents write. No external credentials are needed. Restrict creation, updates and deletion of version tags to trusted maintainers. Tagged commits supply executable workflow code.
2. Merge the changes into main. Inspect [Windows build](https://github.com/axshuri/CS2-Network/actions/workflows/windows-build.yml) or dispatch it manually. Check the commit, tool versions, cache log, tests, imports, startup exit and artifact ID. Download and hash the artifact as described in [BUILD.md](../BUILD.md). Launch on clean Windows 10 and 11 x64 machines before claiming compatibility.
3. On a trusted tested commit, push a fresh numbered preview tag using the [build guide](../BUILD.md). This publishes a real prerelease. Verify the [tag run](https://github.com/axshuri/CS2-Network/actions/workflows/release.yml), all four [release assets](https://github.com/axshuri/CS2-Network/releases), checksums, generated changes, profile and prerelease flag. Confirm no release follows a failed build in a test fork. Use a new stable tag only when ready.

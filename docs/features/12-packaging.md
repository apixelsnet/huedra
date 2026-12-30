# 12 — Packaging and build

How Huedra is built, run, installed and removed.

## Scope
- Build on the server in Docker (`build/Dockerfile`, image `huedra-build`); cross-compile with `cargo-xwin` to `x86_64-pc-windows-msvc`.
- `build/remote-build.sh` syncs the source, runs `build/ci.sh` in the container and copies `huedra.exe` to `dist/`.
- `build/run.ps1` stops a running copy and starts the new one.
- `build/pack-release.ps1`: release folder with the zip, `release.toml` and minisign signatures (see 11).
- Start-up entry (HKCU Run) on first start; `huedra uninstall` removing every key Huedra wrote.

## Notes
- The server name is read from `HUEDRA_BUILD_HOST` or the git-ignored `build/local.env`; it never appears in committed files.
- `cargo-xwin` downloads the Microsoft CRT and SDK files. Their free terms are accepted in the image (`XWIN_ACCEPT_LICENSE=1`); no paid license is involved.
- The C runtime is linked statically (`.cargo/config.toml`), so no Visual C++ redistributable is needed.
- Cache: Docker volumes `huedra-cargo`, `huedra-advisory`, `huedra-xwin` and the `build/huedra/target` folder on the server. Clear only these, and only before a release or measured build, after a toolchain bump, or when a build looks stale. Never a global Docker prune.
- Dependency checks use `cargo deny` (advisories, licenses, bans, sources); a separate `cargo audit` would only repeat its advisory check.

## Done when
A clean clone builds with one command, and the release zip installs, starts with Windows and uninstalls without leftovers.

## Result (2026-10-31) — phase 0
Code: `build/Dockerfile`, `build/ci.sh`, `build/remote-build.sh`, `build/run.ps1`, `.cargo/config.toml`, workspace `Cargo.toml`.
- Image `huedra-build`: Rust 1.99.1 (bookworm), clang, lld, llvm, cargo-xwin 0.23.1, cargo-deny 0.20.2.
- `ci.sh` passes: fmt, clippy for Linux and for Windows with `-D warnings`, cargo deny (advisories, bans, licenses, sources), tests (1), docs with `-D warnings`, Windows release build.
- `huedra.exe` is 214 016 bytes. It imports KERNEL32 but not `VCRUNTIME140.dll`, so the static C runtime works.
- `/IGNORE:4099` hides the linker's "no PDB for libcmt.lib" warnings; Microsoft does not ship those symbols.
- First run downloaded the Microsoft CRT and SDK files in 52 s; later builds reuse the `huedra-xwin` volume.

Verified on this PC: `build/run.ps1 --version` prints `Huedra 0.1.0` and exits 0; an unknown argument exits 2.
Not verified: a build from a fresh clone on another machine; the image build time from an empty Docker cache was not measured.

Open: cargo deny warns that allow-listed licenses are unused, because there are no dependencies yet.

## Result (2026-10-31) — phases 1 and 2
- `build/remote-fmt.sh` runs `cargo fmt` on the server and copies the formatted crates back (Rust is not installed on this PC).
- `ci.sh` runs `cargo fetch` first, so new dependencies update `Cargo.lock` minimally and every later step runs `--locked`.
- `build.rs` embeds the manifest (`/MANIFESTINPUT`) and a `.res` with version information and the icon (`llvm-rc` from the image).
- Windows Defender quarantined the first phase 2 build, run from the Temp folder, as `Trojan:Win32/Bearfoos.A!ml` (a machine-learning heuristic) seconds after it switched HDR. After adding version information and the icon, and running from `dist\`, the same tests ran without detection. Code signing remains the real remedy and is still deferred.
- Executable size: 1.13 MB (the 256 px icon is about 260 KB of it).

## Result (2026-10-31) — phase 3
- `deny.toml` checks only the shipped target (`x86_64-pc-windows-msvc`); with both targets, Linux-only dependencies of Windows-only crates (zbus through Slint's winit backend) entered the graph. Newly allowed licenses: BSD-2-Clause, BSL-1.0 and `LicenseRef-Slint-Royalty-free-2.0` (attribution shown in General > About). `RUSTSEC-2026-0192` (ttf-parser unmaintained, used by Slint) is ignored with a note.
- Release profile now `opt-level = "z"`: 10.2 MB with `"s"`, 9.3 MB with `"z"`. That is above the 8 MB target; most of the size is Slint's text and accessibility stack. Executable packers were ruled out because they trigger antivirus false positives.

## Result (2026-10-31) — open items
- Executable size after the settings-window fixes: 9.38 MB (9,375,744 bytes). Built without Slint's `accessibility` feature it is 9.19 MB, so the screen-reader support costs only 187 KB and stays. The rest is Slint itself (text layout and shaping, system fonts, number formatting data, SVG text), which its features do not switch off while `std` is on. The 8 MB target is not reachable without replacing the UI toolkit; it needs a new figure. After the settings window stopped using the Fluent widgets: 9.29 MB (9,292,288 bytes).

Size limit set by the owner: 10 MB (10,000,000 bytes). `build/ci.sh` fails the build above it. With game icons (PNG and JPEG decoding): 9.47 MB (9,472,512 bytes).

Pre-release checklist (testers on other machines, before the first public release):
- Windows 10, or Windows 11 before 24H2: HDR on and off through the older interface (01).
- A display at 150 % and at 200 % in Windows: the settings window and the tray icon (08, 07).
- Narrator or NVDA: every page of the settings window can be read and used (08).

## Result (2026-10-31) — phase 4
- `huedra uninstall` exists early because Launch with HDR writes a registry key: it closes the tray and removes every value and key Huedra writes (start-up value, "Start with HDR" menu entry). See 06.

## Result (2026-11-01) — phase 5
Code: `build/pack-release.ps1`, `startup_entry` in `crates/huedra/src/app.rs`, `uninstall` in `crates/huedra/src/launch.rs`, `minisign` in `build/Dockerfile`, update variables in `build/remote-build.sh`; `README.md`, `SECURITY.md`, `CHANGELOG.md`.
- `pack-release.ps1` reads the version from `huedra.exe --version` and writes `dist\release\<version>\`: `huedra.exe`, `release.toml` (LF, no byte-order mark) and `huedra-<version>-windows-x64.zip` (program, README, SECURITY, CHANGELOG, PRIVACY and LICENSE). With `-SecretKey` it signs the manifest and the zip with minisign.
- Start-up entry: written on the first start (no settings file yet) of a non-portable copy, because Start with Windows is on by default; rewritten when the entry names a program that no longer exists. Portable copies never touch it.
- `uninstall` now names both data folders (roaming and local).
- README follows Best-README-Template, with the questions from the plan (anti-cheat, what leaves the PC, SmartScreen, the black flash, removal, tested hardware).

Performance targets, measured on this PC (Windows 11 build 26300):

| Target | Result |
| --- | --- |
| Start-up to tray icon ≤ 100 ms | 20–46 ms from process creation (log line); 119 ms on the very first run of a newly copied exe (antivirus scan) |
| Library scan ≤ 200 ms | 3–4 ms; 91 ms on that first run |
| Settings window ≤ 300 ms | 38–51 ms to the first turn of its event loop (hidden desktop, 4 runs) |
| Tray memory ≤ 4 MB | 1.5 MB private working set, 2 threads, about 12 minutes after start; 1.98 MB private working set (2.87 MB private bytes, 5 threads, 196 handles) after 8 h 17 min |
| Idle wake-ups: none between events | PC untouched (2026-11-01, raw per-thread counters, read each minute): 12 context switches in 10 minutes, none in 6 of the 10 minutes, 0 ms CPU; 156 ms CPU in 8 h 17 min. The few switches are Windows thread-pool threads, not the message loop. (An earlier run during other tests saw about 995.) |
| Switch request ≤ 50 ms | 2 ms (mode Always HDR, both displays on) and 0 ms (hold time over, both back to SDR); the `mode hdr` command returned after 700 ms, which includes Windows switching both displays |
| Executable | 9,883,136 bytes without an update key, about 9.94 MB with one (limit 10,000,000) |

Verified on this PC: a non-portable copy's first start wrote `HKCU\...\Run\Huedra` with its quoted path and logged "Huedra will start with Windows."; `huedra uninstall` closed it and left neither the Run value nor the `exefile` menu key; no Huedra process remained. `pack-release.ps1` without a key packed a test release (zip 5.2 MB, manifest read back by the updater after signing in the build container).
Not verified: `pack-release.ps1 -SecretKey` with minisign on this PC; a release from a fresh clone. (Idle, memory after an hour and switch timing were measured on 2026-11-01, above.)

Note: `uninstall` and `update` act on whichever tray owns the per-user pipe, including a copy started from another folder.

Status: done except the open measurements above; publishing waits for license and hosting.

## Result (2026-11-01) — GitHub Actions
Code: `.github/workflows/ci.yml`, `.github/workflows/release.yml`, `build/check-changelog.ps1`, `extras/browser/CHANGELOG.md`.
- Two workflows: `ci.yml` checks pushes to `main` and pull requests and publishes nothing; `release.yml` publishes, started by a pushed tag `vX.Y.Z` or by Run workflow (patch, minor, major or an exact version), which tags the tip of `main` itself. The version comes from the tag and is written into `Cargo.toml` for that build only; the first release without tags takes the `Cargo.toml` version. `release.yml` calls `ci.yml` (`workflow_call`) with the version and tag, so a release runs every check.
- `build` (Ubuntu): builds `build/Dockerfile` (layers kept in the Actions cache) and runs `build/ci.sh` in it, as `remote-build.sh` does on the server. Two Actions caches, written only by pushes to `main`: downloads (Cargo registry, Microsoft CRT and SDK files) and `target` without its incremental and doc folders. The runner's unused SDKs are deleted first: the first run filled the disk while packing a single cache of everything. Fails when `ci.sh` had to change `Cargo.lock`. Uploads `huedra.exe`.
- `windows` (Windows Server 2025): `huedra.exe --version` must print the expected version and an unknown option must exit 2; changelogs (`check-changelog.ps1`): `CHANGELOG.md` needs an Unreleased section, and for a release a section for the version or a non-empty Unreleased one; `extras/browser/CHANGELOG.md` needs a section for the extension's version. Then `pack-release.ps1` and `pack-extension.ps1`. Uploads the release folder and the extension zip (kept 7 days).
- `release.yml` `publish`: the program must be the tag's version; the notes are that version's section of `CHANGELOG.md`, else its Unreleased section, followed by GitHub's generated list; with the `MINISIGN_SECRET_KEY` and `MINISIGN_PASSWORD` secrets it signs `release.toml` and the zip; it adds `SHA256SUMS` and publishes every file (a second run for the same tag replaces the files). Without the key the release is published unsigned with a warning, and the updater refuses it.
- Repository variables `HUEDRA_UPDATE_KEY` and `HUEDRA_UPDATE_URL` go into the build when set.
- Actions pinned to commit hashes; the workflow token reads only, except `release`, which writes contents.

Verified on GitHub (run of commit cc3b1f2): `build` green in 22 min from empty caches (96 tests; every `ci.sh` step); `windows` green in 18 s (`--version` on Windows Server 2025, changelog check, both packs, artifacts uploaded). The cache save failed for lack of disk space, fixed as above: the next run (commit 59f7e76) was green in 17 min and saved both caches (build output 4.4 GB on disk, 1.04 GiB stored; downloads 299 MiB); the Docker image came from its layer cache.
With warm caches (commit 94f6df5): `build` 5 min 46 s, `windows` 25 s, both green.
Not verified: `release.yml` (no tag pushed yet); signing in Actions (no secret set).

## Result (2026-11-01) — license and signing key
- License: MIT OR Apache-2.0 (`LICENSE-MIT`, `LICENSE-APACHE`, `license` in the Cargo metadata); both files and `PRIVACY.md` go into the release zip.
- Release signing key made with minisign 0.12 on the owner's PC (password-protected, kept outside the repository). The repository variables `HUEDRA_UPDATE_KEY` (its public key) and `HUEDRA_UPDATE_URL` (the GitHub releases address) are set, so Actions builds check for updates. The secrets `MINISIGN_SECRET_KEY` and `MINISIGN_PASSWORD` are set by the owner.
- minisign on Windows reads the password from a pipe (checked with a throwaway key), as the release job does on Linux.

## Result (2026-11-01) — first release, 0.1.0
- Started with Release > Run workflow (version 0.1.0): the workflow tagged `v0.1.0` on `main`, ran every CI check with that version, signed and published "Huedra 0.1.0" with the zip (5,358,375 bytes), `huedra.exe` (9,944,576 bytes, update key built in), `release.toml`, both signatures, the extension zip (0.3.0) and `SHA256SUMS`. Notes: the 0.1.0 section of `CHANGELOG.md`, then GitHub's list.
- Verified on this PC from the downloaded files: both signatures verify with the release public key (trusted comment "huedra 0.1.0"); every SHA-256 in `SHA256SUMS` matches; `release.toml` names the exe's size and digest; `huedra.exe --version` prints 0.1.0; a portable copy of the release ran `huedra update --check --from` on the release files and answered "Huedra 0.1.0 is up to date", so the program's own signature check accepts the signature made in Actions.
- Not verified: a download through the release address (the repository is private, so the address answers "not found" to the program); an update from 0.1.0 to a later release.

## Result (2026-11-01) — one license, betas, fewer downloads
- License: Apache-2.0 only, chosen by the owner over the MIT/Apache pair (`LICENSE`; `license = "Apache-2.0"`). README: license, contribution terms (section 5) and a Disclaimer section (beta, no warranty, display settings, anti-cheat, no affiliation, game information).
- Releases before 1.0.0 are GitHub pre-releases titled "Huedra x.y.z beta"; 1.0.0 and later are normal releases.
- A version's release holds only what people download: the program zip, its signature and `huedra-browser-extension-<version>.zip`. The notes start with a Downloads table (which file to take) and the minisign command with the public key, then the changelog section. `SHA256SUMS` is gone: GitHub shows each file's SHA-256.
- The updater's files (`huedra.exe`, `release.toml`, `release.toml.minisig`) go to the fixed pre-release `update-channel`, program first and manifest last. `HUEDRA_UPDATE_URL` points there, because `releases/latest/download/` skips pre-releases.
- 0.1.0, first published as a normal release with the `latest` address built in, was withdrawn and published again as a beta.
- Release notes list only what matters to people using Huedra; the project's own build and workflow changes stay out of `CHANGELOG.md`.

## Result (2026-11-01) — who may change what ships
Code: `build/protect-repo.sh`.
- Set now: workflows get a read-only token unless a job asks for more (only the Release workflow's `version` and `publish` jobs write). Running the Release workflow needs write access to the repository, which only its admins have; pull requests come from forks.
- Waiting for a public repository (GitHub offers repository rules on a free organization only for public repositories; the API answered "Upgrade to GitHub Pro or make this repository public"): `main` only through a pull request with one approval and both CI checks green (admins may push directly), no force push or deletion; tags `v*` and `update-channel` changed only by admins and the Release workflow; outside contributors' workflow runs wait for an admin. `bash build/protect-repo.sh` applies all of it once the repository is public.

## Result (2026-11-01) — program icon as PNG, extension icons from CI
- `build.rs` stores the 256-pixel image of the program icon as PNG (Windows reads PNG at that size) instead of a 262 KB bitmap; `png` 0.18 was already in the dependency tree. The build with the disclaimer, the About actions and the update key had reached 10,064,384 bytes; with the PNG it is 9,838,080.
- When the committed extension icons differ from what the code draws, `ci.sh` keeps the new ones and CI uploads them as the artifact `extension-icons`, so icons can be updated without a local build.
- README rewritten for users (logo, tour, features, quick start, questions, support, license, disclaimer); build and contribution notes moved to `CONTRIBUTING.md`; `docs/USER-GUIDE.md` for every setting and task; `.github/FUNDING.yml` shows the Sponsor button (Ko-fi). The README's animated logo (`docs/assets/huedra-logo.svg`) is drawn from the icon's own colors and animates with CSS, and stays still for viewers who ask for reduced motion; the tour (`docs/assets/huedra-tour.gif`, 1.7 MB) and the Games screenshot were taken on a hidden desktop from a portable test copy with default settings.

## Result (2026-11-01) — issues, labels and branches
Code: `.github/ISSUE_TEMPLATE/`, `.github/labels.yml`, `.github/release.yml`, `.github/workflows/labels.yml`, `changelog.yml`, `triage.yml`; CONTRIBUTING.md.
- Issue forms (blank issues off): Bug report, Game or display problem, Feature request, Documentation, Question; links for private security reports, the user guide and the feature docs. Bug and compatibility forms ask for the version, Windows, graphics card, displays and the log.
- 37 labels in `labels.yml`: kind, status, priority, area and changelog. The Labels workflow creates and updates them on a push to `main` that changes the file. The Triage workflow adds the area labels picked in a form (area names contain no commas, since several picks arrive joined by ", "). The Changelog workflow labels a pull request by its title (feat, fix, other), and `release.yml` sorts the generated release notes by those labels.
- Branches are named `feat/`, `fix/`, `docs/`, `perf/`, `refactor/`, `test/`, `ci/` or `chore/`; commit messages and pull request titles follow Conventional Commits (CONTRIBUTING.md).
- README disclaimer: a note that parts of the project were written with the help of AI tools and are reviewed and tested by the maintainer.

## Result (2026-11-01) — artifact retention
- Every artifact the CI workflow uploads (`huedra-exe`, `huedra-release`, `huedra-extension`, `extension-icons`) is kept for 1 day instead of 7, and so is the Docker build record that `docker/build-push-action` uploads (`DOCKER_BUILD_RECORD_RETENTION_DAYS`; it had 90 days). The Release workflow reads them within the same run, so it is unaffected. Logs keep the repository default.

## Result (2026-11-01) — supporters
- `SUPPORTERS.md` lists Ko-fi supporters who ask to be named; the README's Supporters section says what supporters get: their name there, thanks in release notes, preview builds through Ko-fi about a week before each public release, and the `sponsor` label on their issues. No votes or priority, and no feature is locked.
- The Release workflow ends the GitHub release notes with a Thank you section linking `SUPPORTERS.md`; the signed notes for the update dialog are unchanged.
- `.github/labels.yml`: `sponsor` label (pink). `.github/FUNDING.yml` already shows the Ko-fi button; no GitHub Sponsors entry yet.

## Result (2026-11-01) — essential CI runs only
Owner: only the needed runs, and only essential steps (the repository is private, so Actions minutes are paid; builds go through `build/remote-build.sh`).
- `ci.yml` runs on a push to main or a pull request only when a build input changed (`crates/`, `extras/browser/`, Cargo files, `deny.toml`, `clippy.toml`, `.cargo/`, the build scripts, `ci.yml`). A push to main runs the build job alone: no Windows job, no `huedra-exe` upload.
- Pull requests from branches of this repository skip both jobs (shown as skipped, which the branch rules accept); pull requests from forks run both. Releases (also when started by a tag push, told apart by the version) and manual runs run both.
- `docker/build-push-action` no longer uploads its build record or writes a job summary (`DOCKER_BUILD_RECORD_UPLOAD`, `DOCKER_BUILD_SUMMARY` false).
- `changelog.yml` runs on an edit only when the title changed.
- Every pull request starts CI, so the required checks always report (2026-11-03, see below); before, a documentation-only pull request got no CI run and needed the bypass.

## Result (2026-11-01) — third-party licenses
Code: `build/licenses.sh`, `build/about.toml`, `build/about.hbs`, `build/Dockerfile` (cargo-about 0.9.2, `--features cli`), `build/ci.sh`, `build/remote-build.sh`, `build/pack-release.ps1`, `.github/workflows/ci.yml`; `THIRD-PARTY-LICENSES.md`.
- `ci.sh` runs `licenses.sh`, which writes `THIRD-PARTY-LICENSES.md` in the source tree with cargo-about (`--offline`: texts come from the crates, so every machine writes the same file), for the Windows target without build and dev dependencies. Like `Cargo.lock`, `remote-build.sh` copies it back and CI fails when the committed copy differs. `pack-release.ps1` puts it in the release zip.
- Slint: cargo-about 0.9.2 and 0.9.3 drop the text of `LicenseRef-` licenses even when clarified (the filter for them is inverted), so `licenses.sh` appends the royalty-free license from Slint's own crate, with the Slint crates in the Windows dependency tree (`cargo tree`). Its SHA-256 is pinned: a changed text fails the build until it has been read. cargo-about still warns "has no license file" for those crates.
- The accepted licenses match `deny.toml`.

Verified: on the build server, `licenses.sh` writes the file (MIT 189 crates, Unicode-3.0 26, Apache-2.0 7, BSD-3-Clause 2, BSL-1.0 2, Zlib 2, BSD-2-Clause 1, and 9 Slint crates).
Not verified: the CI run on GitHub; the zip from `pack-release.ps1` with the file in it.

## Result (2026-11-01) — size limit 12 MB
- Raised by the owner from 10 MB to 12 MB (12,000,000 bytes) in `build/ci.sh`: the Closing this window setting brought the exe to 9,990,144 bytes, 9,856 under the old limit, because Slint expands each Dropdown into its own code.

## Result (2026-11-01) — run.ps1 removed
- `build/run.ps1` is gone: it ended Huedra with `Stop-Process -Force`, which skips the shutdown that returns displays to SDR. To try a new build, `dist\huedra.exe exit` and then `dist\huedra.exe`; a second start of a running copy only opens its window.

## Result (2026-11-01) — repository rules applied
- Run by the owner after the repository went public: "Protect main" was created as designed. "Protect release tags" was refused (HTTP 422): GitHub does not accept GitHub Actions (`Integration` 15368) as a bypass actor, and without it a creation rule would also stop the Release workflow from tagging versions. The tag ruleset now blocks only moving and deleting `v*` and `update-channel`, admins excepted; creating a tag needs write access, which only admins have.

## Result (2026-11-01) — 0.1.1, the first public release
- Started with Release > Run workflow (version 0.1.1) after the repository went public: every job green (version, build, Windows run and pack, publish). "Huedra 0.1.1 beta" (pre-release): `huedra-0.1.1-windows-x64.zip` (5,521,108 bytes, with `THIRD-PARTY-LICENSES.md`), its signature and `huedra-browser-extension-0.3.1.zip`. The update channel carries `huedra.exe` (10,048,512 bytes with the update key, so above the old 10 MB limit), `release.toml`, `release-notes.md` and their signatures.
- Verified on this PC from the downloads: the zip, `release.toml` and `release-notes.md` signatures verify with the release key (trusted comment "huedra 0.1.1"); the exe's size and SHA-256 match `release.toml`; the extension zip's manifest says 0.3.1; Defender finds nothing in the zip, the exe or the extension zip.

## Result (2026-11-02) — 0.1.2
- Release > Run workflow (version 0.1.2): every job green. "Huedra 0.1.2 beta" with `huedra-0.1.2-windows-x64.zip` (5,522,621 bytes), its signature and the extension 0.3.1 zip; the update channel's `huedra.exe` is 10,055,680 bytes.
- Verified on this PC from the downloads: the zip, `release.toml` and `release-notes.md` signatures verify (trusted comment "huedra 0.1.2"); the exe's SHA-256 matches `release.toml`; the signed notes list the two fixes; Defender finds nothing in the zip or the exe.
- The owner's installed copy updated itself from 0.1.1 to 0.1.2 through the Update available dialog (log: "Huedra was updated from 0.1.1 to 0.1.2."), with its settings kept.

## Result (2026-11-02) — end-to-end pass before 1.0.0
A scripted pass on this PC (two HDR displays) with portable copies of a main build, fake programs standing in for games, players and browsers (a small window whose title, size and display can be changed), UI Automation for the window and the tray menu, and posted key presses for the shortcuts. 174 checks: command line and `hdr` switching, tray modes, toggle, pause, exit returning HDR, HDR turned on outside left alone, games (per display, moving between displays, hold, delay, launcher hand-over, Do not change, Game controls HDR, pause), `launch`, video players and keywords, full screen, browsers with the extension's markers and a streaming site, the three shortcuts, every tray menu item, Report a problem and the offer after a crash, recovery after the tray was killed, `update` from 0.1.0 to 0.1.4, `uninstall` (owner's start-up entry restored afterwards), idle cost (0 ms of processor time over 60 s, 2.2 MB private memory), and the window (see 08).
- Four bugs found and fixed: `launch` with a missing program (06), a display excluded while in HDR (02), Start with Windows in a second copy and two unnamed controls (08). All checks pass on the fixed build.
- Not covered here: the extension inside a real browser (its markers were used instead), RTX Video HDR (it would change the owner's driver setting), sign-in with the start-up entry, Windows 10, other display scales, a screen reader.

## Result (2026-11-02) — 1.0.0, the first stable release
- Release > Run workflow (version 1.0.0): every job green. "Huedra 1.0.0" is a normal release marked Latest (not a pre-release), with `huedra-1.0.0-windows-x64.zip` (5,524,096 bytes), its signature and the extension 0.3.1 zip; the update channel's `huedra.exe` is 10,057,728 bytes.
- Verified on this PC from the downloads: the zip, `release.toml` and `release-notes.md` signatures verify (trusted comment "huedra 1.0.0"); the exe's size and SHA-256 match `release.toml`; `--version` prints 1.0.0; Defender finds nothing.
- The owner's installed copy, started as a double-click starts it, updated from 0.1.4 to 1.0.0 through General › Check for updates and the Update available dialog (log: "Huedra was updated from 0.1.4 to 1.0.0."); the window opened again on 1.0.0, the tray answered, `huedra.previous.exe` was gone and the settings were kept.

## Result (2026-11-02) — 1.0.1
- Release > Run workflow (version 1.0.1): every job green; "Huedra 1.0.1" marked Latest, with the zip, its signature and the extension 0.3.1 zip; the update channel's `huedra.exe` is 10,057,728 bytes.
- Verified on this PC from the downloads: the zip, `release.toml` and `release-notes.md` signatures verify (trusted comment "huedra 1.0.1"); the exe's size and SHA-256 match `release.toml`; Defender finds nothing.
- The owner's installed copy updated from 1.0.0 to 1.0.1 through Check for updates and the Update available dialog; the window opened again on 1.0.1 and `huedra.previous.exe` was gone.

## Result (2026-11-02) — 1.0.2
- Release > Run workflow (version 1.0.2): every job green; "Huedra 1.0.2" marked Latest, with `huedra-1.0.2-windows-x64.zip` (5,526,010 bytes), its signature and the extension 0.3.1 zip; the update channel's `huedra.exe` is 10,058,240 bytes.
- Verified on this PC from the downloads: the zip, `release.toml` and `release-notes.md` signatures verify (trusted comment "huedra 1.0.2"); the exe's size and SHA-256 match `release.toml`; `--version` prints 1.0.2; the notes carry the 1.0.2 fixes; Defender finds nothing.

## Result (2026-11-03) — merging without the bypass
- "Protect main" no longer asks for an approval (`required_approving_review_count` 0, no last-push approval, as in the Mango repository). With one maintainer, who cannot approve their own pull request, every merge needed the admin bypass (`gh pr merge --admin`, or "Merge without waiting for requirements"). A pull request and the two CI checks are still required, force pushes and deletion still refused, and only people with write access can merge, so pull requests from forks still wait for the owner.
- CI's `pull_request` trigger has no path list any more. A pull request that changed nothing on it (only docs or `build/protect-repo.sh`) never started CI, so the two required checks never reported and the merge stayed blocked; skipped jobs count as passed, missing ones do not. Now every pull request starts the workflow: the maintainers' branches skip both jobs, and pull requests from forks run both (free on a public repository). Pushes to `main` keep their path list.

## Result (2026-11-04) — 1.1.1
- PR #36 (Turn HDR on when Steam starts the game, with the 1.1.1 changelog) merged as 3d76642 with a plain squash merge, no bypass. Release > Run workflow (version 1.1.1): every job green; "Huedra 1.1.1" marked Latest, with `huedra-1.1.1-windows-x64.zip` (5,570,873 bytes), its signature and the extension 0.3.1 zip; the update channel's `huedra.exe` is 10,161,152 bytes.
- Verified on this PC from the downloads: the zip, `release.toml` and `release-notes.md` signatures verify (trusted comment "huedra 1.1.1"); the exe's size and SHA-256 match `release.toml`; `--version` prints Huedra 1.1.1; the notes carry the Steam start switch; Defender finds nothing.

## Result (2026-11-04) — 1.1.2
- PR #40 (simpler wording, retaken README tour and Games screenshot) merged as bf54110 and PR #41 (the 1.1.2 changelog) as 6772988, both with a plain squash merge. Release > Run workflow (version 1.1.2) on 6772988: every job green; "Huedra 1.1.2" marked Latest, with `huedra-1.1.2-windows-x64.zip` (5,571,475 bytes), its signature and the extension 0.3.1 zip; the update channel's `huedra.exe` is 10,161,152 bytes.
- Verified on this PC from the downloads: the zip, `release.toml` and `release-notes.md` signatures verify (trusted comment "huedra 1.1.2"); the exe's size and SHA-256 match `release.toml`, and the zip's exe is the channel's; `--version` prints Huedra 1.1.2; the notes carry the Steam start default and the wording change; Defender finds nothing.
- PR #42 (the tour GIF's colors) merged after the tag; it changes only the README image, not the release.

## Result (2026-11-07) — 1.2.0
- PR #44 (the UI review: Status dashboard, quick panel, Settings with expanders, cover grid, Mica, failure notification, first-run setup, the one-time new look notice, Always SDR turning HDR off, games added by hand matching only their program, and the 1.2.0 changelog) merged as d9f3982 with a plain squash merge. Release > Run workflow (version 1.2.0) on d9f3982: every job green; "Huedra 1.2.0" marked Latest, with `huedra-1.2.0-windows-x64.zip` (6,049,145 bytes), its signature and the extension 0.3.1 zip; the update channel's `huedra.exe` is 11,460,096 bytes (limit 12,000,000).
- Verified on this PC from the downloads: the zip, `release.toml` and `release-notes.md` signatures verify (trusted comment "huedra 1.2.0"); the exe's SHA-256 matches `release.toml`, and the zip's exe is the channel's; `--version` prints Huedra 1.2.0; the notes carry the quick panel, the new look notice, Mica, the Always SDR change and the fix for games added by hand; Defender finds nothing.
- Not verified yet: an installed 1.1.2 updating itself to 1.2.0 through the update channel.

## Result (2026-11-14) — package managers, Firefox listing, code signing
Code: `extras/packaging/` (winget and Scoop manifests and how to update them), `extras/browser/FIREFOXADDONS.md`.
- winget: the three manifests for 1.2.0 (`apixelsnet.Huedra`, the release zip with `huedra.exe` as a portable program and the command `huedra`), at the path a pull request to microsoft/winget-pkgs uses. Scoop: `huedra.json` with `checkver` and `autoupdate`, for a bucket of the project's own or the Extras bucket. Both point at the GitHub release; neither is submitted.
- Firefox Add-ons: a listing sheet with the fields AMO asks for, the reviewer note and what to change in SETUP once listed. The manifest already has a Gecko ID, `strict_min_version` 128 and `data_collection_permissions`.
- Code signing: nothing in the code. The free route for an open-source project is the SignPath Foundation (an application by the owner, with the repository's details); a paid certificate or Azure Trusted Signing are the others. Once one exists, the signing step goes in `ci.yml`'s Windows job after the release build and before `pack-release.ps1`, because `release.toml` records the exe's size and SHA-256, which the minisign signature covers.

Verified on this PC: `winget validate` accepted the manifests ("Manifest validation succeeded."); the SHA-256 is that of the published 1.2.0 zip; the Scoop file is valid JSON.
Later the same day the owner ran `web-ext lint` (10.8.0): 0 errors, 2 warnings, both that `data_collection_permissions` needs Firefox 140 (Android 142) while `strict_min_version` is 128.
Not verified: installing through winget (local manifests need an administrator setting) or Scoop (not installed here); any submission.

## Result (2026-11-14) — code signing policy
- The owner applied to the SignPath Foundation for free code signing. The README has the **Code signing policy** section their review looks for: the attribution line, what is signed (only `huedra.exe` from the Release workflow), who commits, reviews and approves, multi-factor authentication, and the network connections the program makes on its own. Until the application is approved, releases are not Windows-signed, and the section says so.
- `PRIVACY.md` names the icon downloads from `cdn.discordapp.com` (only the list was named before) and the Settings page by its current name.

## Result (2026-11-14) — 1.2.1
- PR #47 (the switch worker, keyboard shortcuts, pause lengths, Auto HDR per game, resolution and refresh rate per game, SDR content brightness, the battery setting, starting without displays, the package manifests) merged as 9748b9e, and PR #49 (the 1.2.1 changelog) as d7b7c62, both with a plain squash merge. Release > Run workflow (version 1.2.1) on d7b7c62, run 43548295797: every job green; "Huedra 1.2.1" marked Latest, not a pre-release, with `huedra-1.2.1-windows-x64.zip` (6,225,984 bytes), its signature and the extension 0.3.1 zip; the update channel's `huedra.exe` is 11,916,800 bytes (limit 12,000,000).
- Verified on this PC from the downloads: the zip, `release.toml` and `release-notes.md` signatures verify (trusted comment "huedra 1.2.1"); the exe's size and SHA-256 match `release.toml`, and the zip's exe is the channel's; `--version` prints Huedra 1.2.1; the notes carry every 1.2.1 entry; Defender finds nothing in the exe or the zip.
- The winget and Scoop manifests in `extras/packaging/` now name 1.2.1 and the zip's SHA-256 (6108e87752fb2c6dd4974f122ad456c69890d4ca3370feff334169402b54fc4f).


## Result (2026-11-16) — size limit 15 MB
- Raised by the owner from 12 MB to 15 MB (15,000,000 bytes) in `build/ci.sh`: the redesigned Games details pane, its dialogs and the new Settings group brought the exe to 12,361,216 bytes. Slint expands each conditional element into its own code (about 4 KB each); making two always present in the setting rows saved 128 KB.
- `huedra uninstall` now also removes the HDR mods Huedra installed (16) and puts back the Auto HDR and RTX HDR values recorded in `graphics.toml` (04). `PRIVACY.md` names the third use of the internet (the mod lists and mod downloads). Verified with a test build (12,412,416 bytes, Defender clean); the owner's start-up entry was exported first and imported again afterward.

## Result (2026-11-16) — 1.3.0
- PR #51 (HDR mods, Auto HDR and RTX HDR per game, the Windows-native look, removing mods installed by hand, the 1.3.0 changelog) merged as 512e4ae with a plain squash merge. The first Release run (43892674871) stopped at `cargo doc -D warnings` (a public doc linked a private function) before anything was published, but its first job had already tagged `v1.3.0` on 512e4ae; PR #52 fixed the link (ed5b7f5), the unused tag was deleted, and Release > Run workflow (version 1.3.0) ran again on ed5b7f5, run 43894520794: every job green; "Huedra 1.3.0" marked Latest, not a pre-release, with `huedra-1.3.0-windows-x64.zip` (6,429,738 bytes), its signature and the extension 0.3.1 zip; the update channel's `huedra.exe` is 12,443,648 bytes (limit 15,000,000).
- Verified on this PC from the downloads: the zip, `release.toml` and `release-notes.md` signatures verify (trusted comment "huedra 1.3.0"); the exe's size and SHA-256 match `release.toml`, and the zip's exe is the channel's; `--version` prints Huedra 1.3.0; the notes carry the 1.3.0 entries; Defender finds nothing in the exe.
- The winget and Scoop manifests in `extras/packaging/` now name 1.3.0 and the zip's SHA-256 (b55402e3ace2a70e7f0a4745b5f14aacef4465ef240330b9f7b2b6ea59b1b403).
- A failed run can leave its tag behind: the version job tags before the build. Delete an unused tag before running Release again for the same version.
- README images: the tour's Settings frame retaken from the sample build with version 1.3.0; the tour GIF (now 820 × 561, 337 frames) and the Games screenshot (1300 × 791) lose the 8-pixel black band on the left, right and bottom that `PrintWindow` captures from Windows' invisible resize frame.

## Result (2026-11-18) — 1.3.1
- PR #54 (see-through Mica cards, the Status card's wave banner with its HDR layer, smooth scrolling of it, the README images, the 1.3.1 changelog) merged as b4b4f44 with a plain squash merge. Release > Run workflow (version 1.3.1) on b4b4f44, run 44274988628: every job green; "Huedra 1.3.1" marked Latest, not a pre-release, with `huedra-1.3.1-windows-x64.zip` (6,444,703 bytes), its signature and the extension 0.3.1 zip; the update channel's `huedra.exe` is 12,466,176 bytes (limit 15,000,000).
- Verified on this PC from the downloads: the zip, `release.toml` and `release-notes.md` signatures verify (trusted comment "huedra 1.3.1"); the exe's size and SHA-256 match `release.toml`, and the zip's exe is the channel's; `--version` prints Huedra 1.3.1; the notes carry the 1.3.1 entry; Defender finds nothing in the exe.
- The winget and Scoop manifests in `extras/packaging/` now name 1.3.1 and the zip's SHA-256 (51c87d8443592db4d6f8ca6f6480d3bb0ee3ac2901a1d9a58c1ed1311bd7b40a).
- README tour: the Settings frame retaken from the sample build with version 1.3.1.

## Result (2026-12-20) — 1.4.0
- PR #60 (choose the games that use HDR, the Games page redesign, setting tooltips and icons, the Show menu, the Xbox app early start from #59, and #56's peak brightness, calibration link, HDR mod updates, settings backup and emulators; the 1.4.0 changelog) merged as fd2fa2e with a plain squash merge. Release > Run workflow (version 1.4.0) on fd2fa2e, run 50569998754: every job green; "Huedra 1.4.0" marked Latest, not a pre-release, with `huedra-1.4.0-windows-x64.zip` (6,743,368 bytes), its signature and the extension 0.3.1 zip; the update channel's `huedra.exe` is 13,406,208 bytes (limit 15,000,000).
- Verified on this PC from the downloads: the zip, `release.toml` and `release-notes.md` signatures verify (trusted comment "huedra 1.4.0"); the exe's size and SHA-256 match `release.toml`, and the zip's exe is the channel's; `--version` prints Huedra 1.4.0; the notes carry the 1.4.0 entry; Defender finds nothing in the exe.
- The winget and Scoop manifests in `extras/packaging/` now name 1.4.0 and the zip's SHA-256 (5d894369650828956da126b31445602b473e4a20ebbbe4dd7252ab7f07d9eef3).

## Result (2026-12-30) — 1.4.1
- PR #63 (each game's own PCGamingWiki page, #62) merged as aa173a4 and PR #64 (changelog section named 1.4.1) as 85880cc, both plain squash merges; the CI run on `main` was green before the release started, because the workflow tags before it builds. Release > Run workflow (version 1.4.1) on 85880cc, run 52667892390: every job green; "Huedra 1.4.1" marked Latest, not a pre-release, with `huedra-1.4.1-windows-x64.zip` (6,752,026 bytes), its signature and the extension 0.3.1 zip; the update channel's `huedra.exe` is 13,420,032 bytes (limit 15,000,000).
- Verified on this PC from the downloads: the zip, `release.toml` and `release-notes.md` signatures verify (trusted comment "huedra 1.4.1"); the exe's size and SHA-256 match `release.toml`, and the zip's exe is the channel's; `--version` prints Huedra 1.4.1; the notes carry the 1.4.1 entry; Defender finds nothing in the exe or the zip.
- The winget and Scoop manifests in `extras/packaging/` now name 1.4.1 and the zip's SHA-256 (1a74650c4f988321e2291c8df65c5145ff6da1924977528fad9098ccdbf65ea1).

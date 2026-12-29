# Dependencies

Which crates this project has reviewed, how one enters the manifest, and which are ruled out.

The native-passthrough foundation now uses its reviewed command-line, error, diagnostics, serialization, configuration, path, and process dependencies. Secure session storage added the profile and digest dependencies to the shipped graph, since the first profile and the first composed-settings digest are the triggers those two names were waiting on. The CLI-artifacts rung added the two generator dependencies for the same reason, the `completion` and `man` verbs being the triggers those names were waiting on. Which crates and versions are present remains the manifest and lockfile's fact; later-slice candidates stay reviewed but absent until their triggers occur.

## No version numbers here

This page names crates and never versions. Versions are resolved by `cargo add` and recorded in the lockfile, which is committed. A version written into prose is stale the week after it is written, and a reader who trusts it pins the project to the past.

## Reviewed candidates

These crates have been assessed as appropriate for this project. Being on this list does not put a crate in the manifest. A crate is added when a specific piece of work needs it, and not before — an unused dependency is compile time, audit surface, and supply-chain risk bought for nothing. A lint catches unused dependencies; see [testing and quality](./testing-and-quality.md).

### Command line

| Crate                           | Why                                                           | Skip if                                                                          |
| ------------------------------- | ------------------------------------------------------------- | -------------------------------------------------------------------------------- |
| `clap` (derive, env, wrap_help) | The ecosystem standard. Derive keeps parse-shape declarative. | Never — the wrapper needs a parser                                               |
| `clap_complete`                 | Shell completions generated from the same grammar as help     | Completions are dropped                                                          |
| `clap_mangen`                   | Man pages from the same grammar                               | Never — [ADR-0016](../decisions/ADR-0016-ship-man-pages.md) commits to man pages |

Note that `clap` alone cannot express this wrapper's passthrough; see [the CLI surface](./cli-surface.md) for the pre-split contract.

### Errors

| Crate       | Why                                                        | Skip if                                                                                   |
| ----------- | ---------------------------------------------------------- | ----------------------------------------------------------------------------------------- |
| `thiserror` | Derives typed error enums without hand-written boilerplate | Never — the exit-code matrix needs typed errors                                           |
| `anyhow`    | Ergonomic error reporting at the outermost boundary        | Its use is confined to the entry point; see [coding conventions](./coding-conventions.md) |

### Diagnostics

| Crate                                  | Why                                            | Skip if                                                                       |
| -------------------------------------- | ---------------------------------------------- | ----------------------------------------------------------------------------- |
| `tracing`                              | Structured, leveled instrumentation with spans | Never                                                                         |
| `tracing-subscriber` (env-filter, fmt) | Subscriber and `RUST_LOG` filtering            | Its transitive graph violates the deny policy; use a project-owned subscriber |
| `tracing-appender`                     | Non-blocking file sink with rotation           | Its transitive graph violates the deny policy; use the project-owned worker   |

### Human presentation

| Crate      | Why                                                                                                                                                          | Skip if                                                                         |
| ---------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------ | ------------------------------------------------------------------------------- |
| `anstream` | Applies or strips ANSI at the stream, so a renderer writes one string and the decision made by the [colour ladder](./presentation.md#colour) is applied once | The named surfaces stay plain, which retires colour rather than hand-rolling it |
| `anstyle`  | The style vocabulary `anstream` composes, with no runtime of its own                                                                                         | It arrives only through `anstream`, which is the normal case                    |

Both are maintained under the [`rust-cli` organization](https://github.com/rust-cli/anstyle), are dual MIT or Apache-2.0, carry no advisory, and are already resolved in the lockfile through `clap`'s default features — so admitting them adds a direct edge rather than a new subtree. They are named here because a renderer may not reach for a styling crate that this page has not reviewed. `owo-colors` and `nu-ansi-term` render style but do not own the stream, which is where the single ladder decision has to be applied, so neither replaces `anstream`.

### Serialization

| Crate                        | Why                                                                                 | Skip if                         |
| ---------------------------- | ----------------------------------------------------------------------------------- | ------------------------------- |
| `serde` (derive)             | The ecosystem standard                                                              | Never                           |
| `serde_json`                 | The child's settings are JSON; the merge engine operates on its value type          | Never                           |
| `toml`                       | The wrapper's own configuration format                                              |                                 |
| `serde-saphyr` (deserialize) | Profiles are YAML. It parses in safe Rust, straight into the typed profile structs. | Profiles move to another format |

`serde-saphyr` and its parser `granit-parser` deny unsafe code, are dual MIT or Apache-2.0, and carry no RustSec advisory. One maintainer carries both and releases often, so the unmaintained check of `cargo deny` stays on, and the pinning tests in `src/domain/profile.rs` and `src/domain/strategy.rs` fail when an upgrade moves a parse result. Its declared minimum Rust is below this crate's. Only the `deserialize` feature is enabled, with default features off: nothing here writes YAML. It adds its parser, a snippet renderer, and their small helpers to the lockfile, with no duplicate version; `encoding_rs` among them brings a BSD-3-Clause notice, which the allow-list covers. `serde_json` and `toml` read no YAML, and every serde YAML crate built on libyaml is [ruled out](#ruled-out). It has no value tree, which this project does not need: every profile field is typed. [ADR-0127](../decisions/ADR-0127-parse-yaml-with-serde-saphyr.md) records the choice, and `src/domain/yaml.rs` owns its parser options.

### Configuration and paths

| Crate                 | Why                                                                                                                                                                                                                                                                                                                                       | Skip if                                                                              |
| --------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------ |
| `figment` (env, toml) | Layered configuration with the precedence model this project needs, and provenance                                                                                                                                                                                                                                                        | The layering is hand-rolled, which is more code for less                             |
| `directories`         | XDG resolution with the specification's defaults. Relative and empty values are discarded in favour of the default, matching the specification — behaviour verified in source, not stated in the crate's rendered documentation, so it is registered in [research tracking](./research-tracking.yaml) rather than relied on as a contract | Its transitive graph violates the deny policy; resolve from the environment snapshot |
| `camino` (serde1)     | UTF-8 paths, so path handling in the config layer avoids lossy conversions                                                                                                                                                                                                                                                                | Only where paths are known-UTF-8. Boundary paths stay OS strings.                    |

### Process and system

| Crate      | Why                                                                                                                                  | Skip if                                         |
| ---------- | ------------------------------------------------------------------------------------------------------------------------------------ | ----------------------------------------------- |
| `rustix`   | Safe, direct system calls — ownership checks, process identity, terminal attributes, and random bytes — without a raw `unsafe` block |                                                 |
| `sha2`     | The account token's `sha256[..8]` and the composed-settings input digest; RustCrypto, and the only hash the project needs            |                                                 |
| `libc`     | Only where `rustix` has no equivalent                                                                                                | `rustix` covers the need, which it usually does |
| `tempfile` | Atomic write-then-rename, and hermetic test directories                                                                              | Never                                           |

### Asynchrony

| Crate                | Why                                     | Skip if                                                                                                                                                               |
| -------------------- | --------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `tokio` (rt, macros) | Only if concurrency is genuinely needed | Probably skip. A wrapper that spawns one child and waits has no need for an async runtime. Add it only when a specific requirement demands it, and record the reason. |

### Testing

| Crate        | Why                                                      |
| ------------ | -------------------------------------------------------- |
| `assert_cmd` | Runs the compiled binary and asserts on its behaviour    |
| `predicates` | Composable assertions on output                          |
| `insta`      | Snapshot testing, for help output and structured reports |
| `assert_fs`  | Filesystem fixtures and assertions                       |
| `tempfile`   | Hermetic per-test directories                            |
| `proptest`   | Property tests, notably argv round-tripping              |

### Development tooling — `xtask` only

These belong to the `xtask` workspace member ([ADR-0014](../decisions/ADR-0014-xtask-workspace-for-dev-tooling.md)) — which [does not exist yet](../explanation/architecture.md#one-shipped-crate-plus-xtask) — and never enter the shipped binary's dependency graph. That separation is the reason the generator lives in `xtask` at all, so adding one of these to the wrapper's own manifest defeats the point.

| Crate                   | Why                                                                              |
| ----------------------- | -------------------------------------------------------------------------------- |
| `schemars`              | JSON Schema derived from the configuration types; field docs become descriptions |
| `toml_edit`             | Renders the annotated example with comments, which a plain serializer cannot     |
| `claude-session` (path) | The library target, for the configuration types the generator reflects over      |

## Deferred

Reviewed, not needed yet. Named here so the decision is not re-made from scratch:

| Crate                                      | Unlocked by                   |
| ------------------------------------------ | ----------------------------- |
| `anstream`, `anstyle`                      | The first coloured surface    |
| `schemars`, `toml_edit`                    | The `xtask` example generator |
| `proptest`, `cargo-mutants`, `cargo-bloat` | The advanced test tier        |

## Ruled out

| Crate                      | Instead                                          | Why                                                                                                                                                                                                                                                             |
| -------------------------- | ------------------------------------------------ | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `dirs`                     | `directories`                                    | Less maintained, and weaker about the specification's edge cases                                                                                                                                                                                                |
| `chrono`                   | `time`                                           | Historically larger audit surface; `time` covers this project's needs                                                                                                                                                                                           |
| `lazy_static`              | `LazyLock`                                       | Superseded by the standard library                                                                                                                                                                                                                              |
| `fs4`, `fd-lock`, `fslock` | `std::fs::File::lock`                            | All predate the standard library's own advisory lock, stable since 1.89 against an MSRV of 1.97 ([ADR-0060](../decisions/ADR-0060-lock-the-writes-that-are-not-derivable.md))                                                                                   |
| `cap-std`, `openat`        | Non-following metadata checks                    | Both exist to confine traversal against untrusted input, which [ADR-0061](../decisions/ADR-0061-protect-storage-from-accidental-local-drift.md) places out of scope; the checks the wrapper does run need no capability handle                                  |
| `serde_yaml`               | `serde-saphyr`                                   | Deprecated and unmaintained                                                                                                                                                                                                                                     |
| `serde_yaml_ng`            | `serde-saphyr`                                   | It parses with `unsafe-libyaml`, which RustSec marks unmaintained with no fixed version ([ADR-0127](../decisions/ADR-0127-parse-yaml-with-serde-saphyr.md))                                                                                                     |
| `serde_norway`             | `serde-saphyr`                                   | It parses with `unsafe-libyaml-norway`, a fork of the same unsafe parser                                                                                                                                                                                        |
| `yaml_serde`               | `serde-saphyr`                                   | Its parser `libyaml-rs` is libyaml translated to unsafe Rust by c2rust, with no commit since March 2026                                                                                                                                                         |
| `serde_yml`                | `serde-saphyr`                                   | Unsound and unmaintained, with no patched release, under [RUSTSEC-2025-0068](https://rustsec.org/advisories/RUSTSEC-2025-0068.html)                                                                                                                             |
| `env_logger`               | `tracing-subscriber`                             | This project uses `tracing`, and mixing facades gives two configuration surfaces                                                                                                                                                                                |
| `structopt`                | `clap` derive                                    | Merged into `clap`                                                                                                                                                                                                                                              |
| `failure`                  | `thiserror` and `anyhow`                         | Long deprecated                                                                                                                                                                                                                                                 |
| `ansi_term`                | `anstyle` and `anstream`                         | Unmaintained with no patched release under [RUSTSEC-2021-0139](https://rustsec.org/advisories/RUSTSEC-2021-0139.html)                                                                                                                                           |
| `termcolor`                | `anstyle` and `anstream`                         | Supported for existing code but maintenance-only for a new project; [Cargo migrated to `anstream`](https://github.com/rust-lang/cargo/issues/12627) for the same feature set and a simpler API                                                                  |
| `sysexits`                 | One hand-rolled enum                             | It cannot express the codes this wrapper owns outside the convention — `1`, `126`, `127`, a child status in `0..=255` — so adopting it would split the code set across two owners ([ADR-0035](../decisions/ADR-0035-convert-the-typed-error-to-a-code-once.md)) |
| `openssl` (direct)         | The platform's TLS, or none                      | An unnecessary C build dependency for a program that makes no network calls                                                                                                                                                                                     |
| Rust `keyring` family      | Private file or out-of-process credential helper | Its headless-Linux keyutils backend is memory-only and cannot provide reboot persistence; [ADR-0029](../decisions/ADR-0029-use-a-credential-helper-process-boundary.md) keeps secure-store integration outside the process                                      |
| `signal-hook`              | Nothing — one process needs no forwarding        | Async-signal-safe registration was reviewed for the supervision spawn-and-wait obliges; [ADR-0084](../decisions/ADR-0084-exec-the-child-instead-of-supervising-it.md) replaced the wrapper's image with the child's, leaving no handler to install              |

Pseudo-terminal scraping of child token output is rejected architecturally by [ADR-0027](../decisions/ADR-0027-ingest-secrets-only-from-stdin-or-a-terminal.md). It authorizes no PTY or presentation-parser dependency; no unassessed crate is named.

## Adding a dependency

Follow this admission procedure in order:

1. Name the concrete requirement and the durable contract or round that needs it now. Unused or speculative additions fail.
2. Select the target graph explicitly: shipped wrapper, test/development only, or `xtask`. Development-tooling crates never enter the shipped graph.
3. Require the crate to appear in the reviewed table. If it is deferred, its named unlock condition must have occurred. A ruled-out crate requires a replacement or superseding ADR when its rejection is architectural.
4. Before adding an unlisted crate, update this page with its maintenance or successor status, licence compatibility, RustSec and advisory state, MSRV compatibility, minimal feature set, direct purpose, transitive size and duplication, and why the standard library or an existing crate is insufficient. A hard-to-back-out dependency or policy exception requires an ADR; a routine reviewed candidate does not.
5. Add it with `cargo add` against the correct package and dependency class, using `--dev` for test-only use, only required features, and disabled default features when the assessment says they are unnecessary. Let Cargo write the version and lockfile.
6. Use a known-broken-latest workaround or deliberate exact pin only with a manifest-adjacent reason, upstream issue or source, and revisit trigger. Use an ADR when the exception is architectural rather than temporary.
7. Verify `cargo metadata --locked`, the round's build and tests, `cargo deny check advisories bans sources licenses`, `cargo audit`, `prek run cargo-machete --all-files --hook-stage manual`, and the full hook gate. Remove a dependency with `cargo rm`, then rerun the same checks.

`cargo add` is the only normal writer: never hand-edit a dependency table or write a version string. For example:

```bash
cargo add clap --features derive,env,wrap_help
```

The states are distinct: reviewed authorizes consideration, not installation; deferred names the trigger; the manifest records present use; the lockfile records resolution; ruled out records a rejected approach. They are not interchangeable statuses.

## Lockfile and supply chain

`Cargo.lock` is committed. This is a binary, not a library: reproducible builds are the point, and a lockfile is how a bug report from six months ago is reproducible.

| Gate                          | Enforces                                                                  | Backing                                                  |
| ----------------------------- | ------------------------------------------------------------------------- | -------------------------------------------------------- |
| `cargo deny check advisories` | No known-vulnerable dependency                                            | fails the build                                          |
| `cargo deny check bans`       | No wildcard version requirement; no banned crate; no gratuitous duplicate | fails the build, except `multiple-versions`, which warns |
| `cargo deny check sources`    | Every crate comes from a known registry                                   | fails the build                                          |
| `cargo deny check licenses`   | Every licence is on the allow-list                                        | fails the build                                          |
| `cargo audit`                 | Independent advisory check                                                | fails the build                                          |
| `cargo machete`               | No declared-but-unused dependency                                         | fails the build                                          |

An advisory that `deny.toml` ignores passes `cargo deny` with no output. `scripts/report-ignored-advisories` prints each ignore with its reason in `just deny`, in the `report-ignored-advisories` hook at pre-push and in the `manual` stage, and as a warning annotation in CI. Each ignore has a page under [known issues](./known-issues/README.md) that says what removes it.

The project is dual-licensed MIT or Apache-2.0, and the allow-list is compatible with both.

That tightening was applied in the round that added the first dependency: `wildcards` and the two `sources` keys are `deny`, and every [ruled-out crate](#ruled-out) is in `[bans].deny` carrying the reason this page records, so the prose ruling is the mechanism rather than a convention review has to remember. No `wrappers` escape is granted, because a ruled-out crate arriving transitively is the same signal as a direct one. `multiple-versions` stays a warning, because a duplicate is a judgement about a transitive graph the project does not control.

## Further reading

- [The Cargo Book: specifying dependencies](https://doc.rust-lang.org/cargo/reference/specifying-dependencies.html)
- [`cargo-deny`](https://embarkstudios.github.io/cargo-deny/)
- [The RustSec advisory database](https://rustsec.org/)

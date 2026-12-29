# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/), and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.2.13](https://github.com/gubasso/claude-session/compare/v0.2.12...v0.2.13) - 2026-12-29

### Fixed

- *(storage)* give each atomic write its own temporary name
- *(deps)* take the repaired serde_json 1.0.157

### Other

- *(release)* take release-kit 0.12.7 and its protections
- *(hooks)* warn about stale pins with exobrain outdated
- *(cargo)* compile through kache with a lean dev profile
- *(hooks)* adopt the shared hook sets and the host exobrain CLI
- *(release)* take release-kit 0.10.1 and its project skills
- *(release)* take release-kit 0.10.0 and its project skills
- *(devshell)* run the git hooks with the host hook runner

## [0.2.12](https://github.com/gubasso/claude-session/compare/v0.2.11...v0.2.12) - 2026-11-12

### Added

- *(session)* show the child session id and kind in session list

## [0.2.11](https://github.com/gubasso/claude-session/compare/v0.2.10...v0.2.11) - 2026-11-12

### Other

- *(nix)* ship a bash completion and drop the install recipes

## [0.2.10](https://github.com/gubasso/claude-session/compare/v0.2.9...v0.2.10) - 2026-11-12

### Fixed

- *(config)* stop project discovery at a git ceiling directory

## [0.2.9](https://github.com/gubasso/claude-session/compare/v0.2.8...v0.2.9) - 2026-11-11

### Other

- *(release)* move release-kit to v0.9.10 and state the wrapper scope

## [0.2.8](https://github.com/gubasso/claude-session/compare/v0.2.7...v0.2.8) - 2026-11-11

### Other

- *(gitignore)* drop the retired cog name from the Rust section header

## [0.2.7](https://github.com/gubasso/claude-session/compare/v0.2.6...v0.2.7) - 2026-11-11

### Other

- update Cargo.lock dependencies

## [0.2.6](https://github.com/gubasso/claude-session/compare/v0.2.5...v0.2.6) - 2026-11-11

### Fixed

- *(account)* keep a paste sent as soon as the token prompt appears

## [0.2.5](https://github.com/gubasso/claude-session/compare/v0.2.4...v0.2.5) - 2026-11-09

### Fixed

- *(account)* tell a saved login apart from mcp sign-ins

## [0.2.4](https://github.com/gubasso/claude-session/compare/v0.2.3...v0.2.4) - 2026-11-03

### Fixed

- *(release)* let release-plz write its native changelog

## [0.2.3](https://github.com/gubasso/claude-session/compare/v0.2.2...v0.2.3) - 2026-10-31

### Fixed

- (profile) parse yaml with serde-saphyr instead of serde_yaml_ng

## [0.2.2](https://github.com/gubasso/claude-session/compare/v0.2.1...v0.2.2) - 2026-09-27

### Other

- (release) upgrade release-kit to v0.8.5

## [0.2.1](https://github.com/gubasso/claude-session/compare/v0.2.0...v0.2.1) - 2026-09-27

### Other

- (release) upgrade release-kit to v0.8.3 with local integration

## [0.2.0](https://github.com/gubasso/claude-session/compare/v0.1.10...v0.2.0) - 2026-09-14

### Added

- (session/assets) [breaking] supply skills from the directory claude publishes ([#53](https://github.com/gubasso/claude-session/pull/53))

## [0.1.10](https://github.com/gubasso/claude-session/compare/v0.1.9...v0.1.10) - 2026-09-14

### Other

- (release) take the release-kit landing to 0.4.0 ([#50](https://github.com/gubasso/claude-session/pull/50))

## [0.1.9](https://github.com/gubasso/claude-session/compare/v0.1.8...v0.1.9) - 2026-09-09

### Added

- (session) name and find sessions across container scopes ([#48](https://github.com/gubasso/claude-session/pull/48))

## [0.1.8](https://github.com/gubasso/claude-session/compare/v0.1.7...v0.1.8) - 2026-09-09

### Other

- (security) state a vulnerability reporting path ([#44](https://github.com/gubasso/claude-session/pull/44))

## [0.1.7](https://github.com/gubasso/claude-session/compare/v0.1.6...v0.1.7) - 2026-09-09

### Other

- (release) move release-kit to 0.3.5

## [0.1.6](https://github.com/gubasso/claude-session/compare/v0.1.5...v0.1.6) - 2026-09-09

### Other

- (readme) state a released crate ([#40](https://github.com/gubasso/claude-session/pull/40))

## [0.1.5](https://github.com/gubasso/claude-session/compare/v0.1.4...v0.1.5) - 2026-09-09

### Other

- (scorecard) adopt the openssf scorecard workflow ([#38](https://github.com/gubasso/claude-session/pull/38))

## [0.1.4](https://github.com/gubasso/claude-session/compare/v0.1.3...v0.1.4) - 2026-09-09

### Fixed

- (release) match the changelog header to the markdown formatter ([#35](https://github.com/gubasso/claude-session/pull/35))

## [0.1.3](https://github.com/gubasso/claude-session/compare/v0.1.2...v0.1.3) - 2026-09-09

### Other

- (release) take the landing to release-kit 0.3.3 ([#33](https://github.com/gubasso/claude-session/pull/33))

## [0.1.2](https://github.com/gubasso/claude-session/compare/v0.1.1...v0.1.2) - 2026-09-09

### Fixed

- (release) define the dist profile and tag under the protected prefix ([#31](https://github.com/gubasso/claude-session/pull/31))

## [0.1.1](https://github.com/gubasso/claude-session/compare/claude-session-v0.1.0...claude-session-v0.1.1) - 2026-09-09

### Other

- (readme) name the published crate as the install path ([#28](https://github.com/gubasso/claude-session/pull/28))

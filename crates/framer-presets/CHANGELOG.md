# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.8](https://github.com/jcarver989/framer/compare/framer-presets-v0.1.7...framer-presets-v0.1.8) - 2026-12-09

### Fixed

- *(presets)* cache Rust builds only in the release-pr job ([#21](https://github.com/jcarver989/framer/pull/21))

## [0.1.7](https://github.com/jcarver989/framer/compare/framer-presets-v0.1.6...framer-presets-v0.1.7) - 2026-12-09

### Added

- *(presets)* install apt packages with a download cache ([#20](https://github.com/jcarver989/framer/pull/20))

## [0.1.6](https://github.com/jcarver989/framer/compare/framer-presets-v0.1.5...framer-presets-v0.1.6) - 2026-12-02

### Added

- *(presets)* apply Release as a preset on its own

### Fixed

- *(presets)* pin release-plz actions and scope its app token

## [0.1.5](https://github.com/jcarver989/framer/compare/framer-presets-v0.1.4...framer-presets-v0.1.5) - 2026-11-20

### Added

- *(presets)* default Rust monorepos to mise tasks ([#14](https://github.com/jcarver989/framer/pull/14))

## [0.1.4](https://github.com/jcarver989/framer/compare/framer-presets-v0.1.3...framer-presets-v0.1.4) - 2026-11-19

### Fixed

- *(presets)* authenticate release-plz's GitHub App by client ID

## [0.1.3](https://github.com/jcarver989/framer/compare/framer-presets-v0.1.2...framer-presets-v0.1.3) - 2026-11-17

### Added

- fail lint on Cargo warnings and generate a Dependabot config; fix init's framer version ([#10](https://github.com/jcarver989/framer/pull/10))

## [0.1.2](https://github.com/jcarver989/framer/compare/framer-presets-v0.1.1...framer-presets-v0.1.2) - 2026-11-16

### Added

- raise Rust to 1.100 ([#8](https://github.com/jcarver989/framer/pull/8))

## [0.1.1](https://github.com/jcarver989/framer/compare/framer-presets-v0.1.0...framer-presets-v0.1.1) - 2026-10-29

### Added

- *(framer-presets)* run setup steps in the release-plz jobs ([#3](https://github.com/jcarver989/framer/pull/3))

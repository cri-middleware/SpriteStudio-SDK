# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
- **Conversion problems**: a conversion returns what it noticed without stopping on it, things that convert but play back differently from how SpriteStudio shows them. The first is a text part set as a mask (`[text-mask]`), which draws nothing and masks nothing in the players. The Rust API returns them as `Vec<Problem>` from `convert_sspj_to_ssab_files` and its cancellable twin, the C-API through `ss_converter_problem_count` and `ss_converter_problem_at` after `ss_converter_get_result`, the web bindings as `problems` on the result, and `ssconverter-cli` as `Warning:` lines on stderr that leave the exit status alone.

### Changed
- **The converter refuses the per-part Inheritance Settings**: a pack whose root's inheritance rates differ from the defaults, or with a part that does not follow its parent's settings, fails to convert with an error naming the parts. SpriteStudio 6 deprecated these settings and the players do not follow them, so such a pack used to convert and draw differently: a part set not to inherit opacity drew more transparent than in SpriteStudio. SpriteStudio's "Convert Deprecated Features To Ver.6 Compatible." bakes them into keys.

### Fixed
- **Converter version in a packaged crate**: `ssconverter::version_string()` reports the commit the crate was published from. Built from crates.io it reported `+unknown`, and vendored into another git repository, that repository's commit.

## [7.0.0-beta.1] - 2026-11-18

### Added
- **Initial Public Release**: SpriteStudio-SDK (`ssconverter-cli` + `libssruntime`), supporting projects authored in SpriteStudio 7.6 or later.
- **Core Runtime**: Engine-agnostic, `#![no_std]` brain with zero-math integration and SIMD (f32x4) state computation.
- **Features**: Supports Mesh Deformation, Particles (SSEE), Instances, and Skew, 9-Slice and Shape parts.
- **Integrations**: C-API and Web (WASM) ready.
- **Animation Mixing**: a track stack. Tracks fold onto the setup pose in ascending order, each with its own `alpha` and an interpolative or additive operator; several animations can share a track and mix by weight. Covers crossfades (`ss_runtime_crossfade`), overlays, additive offset axes, and fading a track out to the rest pose.
- **Custom Allocator Injection**: `custom_alloc` feature lets game engines / consoles supply their own allocator and abort handler via `ss_custom_alloc` / `ss_custom_free` / `ss_custom_abort` C symbols — no wrapper crate required.
- **Documentation**: bilingual (EN/JA) README, contribution guidelines and Player Porting Guide, the guide also published at https://cri-middleware.github.io/SpriteStudio-SDK/.
- **Minimum Supported Rust Version**: building from source requires Rust 1.100 or newer.

# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
- **`ss_runtime_get_whole_frame_no`** (`get_whole_frame_no` in Rust and JavaScript): the frame to pass to `ss_runtime_get_frame_data` when sub-frames are not drawn. A Player that rounds the frame down itself runs a frame ahead while playback moves backward.

### Changed
- **The error for a text part set as a mask** no longer suggests a 9-slice part as the mask instead, because not every player masks with one. It suggests a shape or Mask part.

### Fixed
- **Ping-pong playback takes the same time at every frame rate**: with an update shorter or longer than a frame, as at half speed or on a display faster than the animation, the playhead jumped by up to two frames at both ends, and a round trip took less time the finer the updates were. It now shows every frame once on the way out and once on the way back, as an instance part does and as SpriteStudio shows one. The frame at each end therefore shows for two frames' time in a row, and a round trip of 5 frames takes 10 where it took 8. Each end is still reported once.
- **Backward playback shows every frame for the same time**: a Player that draws whole frames showed the first frame of a backward animation, or of a backward or ping-pong instance part at a speed other than 1, for no time or a frame too short. `ss_runtime_get_whole_frame_no` gives the frame to draw. Events of a frame passed backward come when the playhead reaches the frame, not when it leaves the one before. `ss_runtime_next_frame` and `ss_runtime_prev_frame` step from the frame that shows.
- **A seek to `NaN`** is ignored.
- **Playing again on the return leg of a ping-pong**: `ss_runtime_play`, `ss_runtime_play_with_start_frame` and `ss_runtime_set_animation_section` start on the outward leg. They kept the backward heading, so an animation set to play once ended on the first update.
- **With frame skip off, nothing moves while paused or stopped**: after updates longer than a frame, the animation went on playing the leftover time while it was held. Playing, seeking and setting a section now drop that time too, where the next playback ran fast.
- **The converter writes nothing outside the output directory**: a project whose image path leads out of it, as `../tex/hero.png` does when the image lies beside the image folder, fails to convert with an error naming the path, and writes nothing. The image used to be copied next to the output directory. Embedding the assets is not affected, nor is a conversion whose copy would be the image itself.
- **The converter checks a bitmap font's page images**: a `.fnt` that names an image outside the project folder is refused, as cell map images, external textures and sounds are.
- **Parts color, shader and texture change of an animation at weight 0**: they show while track 0's main animation has no weight, as on the first frame of a crossfade held by a pause or with `ss_runtime_set_source_weight` at 0. The frame data held the values without the flags that tell a Player to use them.
- **The converter finds a cell map in a folder**: an animation that names its cell map with the folder, as `parts/hero.ssce`, was converted without the cell map and its image, with no error, and drew nothing.
- **The converter follows the parent's hide settings**: a part set to follow its parent's Inheritance Settings was hidden with its parent when the project still held an old hide rate for the part. The per-part Inheritance Settings are refused, so no part inherits hide.
- **A sequence pack with no sequences converts**: a `.ssqe` with an empty list failed the whole project.
- **`ss_runtime_reset` stops playback**: `ss_runtime_is_clock_playing` and `ss_runtime_is_clock_pausing` kept their values until the next resource or animation was set.
- **Starting an instance child in the Player Porting Guide**: the sample starts the child with `ss_runtime_play_with_start_frame` at `child_frame_no`. With `ss_runtime_play`, the instances and effects inside a child that follows the parent's frame were looked up at the start of its section for that tick.
- **Three statements in the Player Porting Guide**: the buffers of a frame end with a setup, a bind, a reset or a destroy too, not only with the next `ss_runtime_get_frame_data`; lookups and reads that answer `-1` or `NaN` record no reason for `ss_runtime_get_last_error`; and adding up the mask bits works only while the triangles of one mask do not overlap each other. The runtime does not change.

## [7.0.0] - 2026-12-24

### Added
- **`ssconverter-cli --json`**: prints one JSON object on stdout in place of the progress log. For each project it lists the binaries written, with the animation or sequence names each holds, and the assets they load, or the error that stopped it; it also lists the paths given that do not exist. A script or a coding assistant reads it instead of parsing the log. The exit status does not change.
- **What a conversion wrote, in Rust**: `convert_sspj_to_ssab_files` and `convert_sspj_to_ssab_files_cancellable` return `ConvertedFiles` (the output directory, each binary with its kind and names, and the assets) where they returned `()`. A caller that only applies `?` is unaffected. The C ABI and the wasm bindings do not change.

### Changed
- **FlatBuffers 26.12.11**: `ssab`, `ssruntime` and `ssconverter` depend on the `flatbuffers` crate 26.12.11, up from 25.12.19. A crate that uses `flatbuffers` alongside them, as the `ssab` converter example does, moves to 26.12.11 with them. The `.ssab` and `.ssqb` the converter writes and the frame data the runtime builds do not change.
- **The converter refuses the per-part Inheritance Settings**: a pack whose root's inheritance rates differ from the defaults, or with a part that does not follow its parent's settings, fails to convert with an error naming the parts. SpriteStudio 6 deprecated these settings and the players do not follow them, so such a pack used to convert and draw differently: a part set not to inherit opacity drew more transparent than in SpriteStudio. SpriteStudio's "Convert Deprecated Features To Ver.6 Compatible." bakes them into keys.
- **The converter refuses a text part set as a mask**: a pack with one fails to convert with an error naming the parts. SpriteStudio uses such a part as a mask, but the players draw text themselves and have no glyphs to write the mask with, so the pack used to convert and then draw nothing for the part and mask nothing. Use a shape, 9-slice or Mask part as the mask instead.
- **Independent playback in the Player Porting Guide**: an independently played instance or effect advances only while its parent is playing. The guide told a Player to keep it running while the parent is paused; a Player now passes its slots an elapsed time of 0 while the parent is paused, stopped or finished. The runtime does not change.
- **Events of instance children in the Player Porting Guide**: the guide states that a Player notifies only the events of the top-level animation, not the user data, signal and audio keys of an instance part's child animation.
- **Sequence types in the Player Porting Guide**: the guide says what each `type` of a sequence does after the last item has played. `Last` repeats the last item, `Keep` holds its last frame, and `Top` repeats the whole sequence.
- **The start frame's events wait until playback moves**: an animation paused or stopped right after `ss_runtime_play` or `ss_runtime_play_with_start_frame` no longer reports the events of its start frame while it stands there. `ss_runtime_resume` reports them once, on the first update after it; after `ss_runtime_stop` they are not reported, and the next play reports its own. An animation can now be shown on its first frame, or any other, and kept waiting without a sound or a signal. An animation laid on a track while the character is paused or stopped waits the same way. A game that relied on the events arriving while paused receives them on resume. Seeks report as before, paused and stopped included.
- **Moving the playhead while stopped in the Player Porting Guide**: the guide says a Player draws the destination frame whichever call moves the playhead, paused, stopped and finished included, with the children that follow the parent's frame.
- **Effect seeds in the Player Porting Guide**: the guide says which seed a Player passes to `ss_effect_slot_create`, the XOR of the part index and the effect name hash, so that every Player draws the same particles from a pack. It gave the formula as an example. The runtime does not change.

### Fixed
- **An effect that changes only in independent playback**: when track 0 crossfades or switches to an animation that keys the same effect part on the same frame, and the two keys differ in independent playback, the effect carries on from where it is, as an instance child does. It used to start over.
- **An `OverwriteOnNextKeyframe` override set on the start frame**: a color or cell override set after `play` on a start frame that has a key is kept when a frame is built before the first update. It was handed back to the animation at once.
- **Converter version in a packaged crate**: `ssconverter::version_string()` reports the commit the crate was published from. Built from crates.io it reported `+unknown`, and vendored into another git repository, that repository's commit.
- **Building for Emscripten on Apple Silicon**: `scripts/release-emscripten.sh` runs there. It stopped with an error that `target-cpu=mvp` lacks neon.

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

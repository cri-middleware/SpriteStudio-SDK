> [日本語](./20_limitations.ja.md) | **English**

# Limitations

This is the list of technical constraints of the Brain and ssab that affect Player design. Read it before you start implementing. The detailed explanation of each item, and how to deal with it, are at the link at the end of the item.

## 1. The Player implements text and sound

The Brain neither draws text nor plays sound. It passes only the data in the ssab, plus the draw order and timing.

| Feature | What the Brain passes | What the Player implements |
| --- | --- | --- |
| Text | The settings in the ssab (`PartTypeText`) and the bitmap-font glyph table (`FontBitmap` / `FontGlyphBitmap`). A `DrawBatch` with no geometry that marks the text's position in the draw order | Glyph layout, rasterization of outline fonts, and all of the drawing |
| Sound | Events that carry the playback instructions (sound name, play count, timing) | Loading and playing the audio |

Text has these further constraints:

- A text part authored as a mask (`draw_as_mask`) is left out of the draw plan. It draws nothing and does not work as a mask either.
- Kerning is not stored in the ssab.
- Bitmap-font glyphs are looked up by a 16-bit character code, so characters above U+FFFF are not supported.

→ [9-Slice, Shape, and Text §3](../40_parts/30_special_parts.md#3-text) / [Audio](../50_features/50_audio.md)

## 2. WebAssembly comes in SIMD and non-SIMD builds

The standard web build uses WebAssembly SIMD, so it does not load in runtimes that do not support SIMD. For those environments (such as the NW.js bundled with RPG Maker MZ), we distribute a build that does not use SIMD (`runtime-web-nosimd`). The JavaScript interface is the same; you replace only the `.wasm`.

## 3. Independent-playback parts do not follow reverse playback or seeking

Instance parts and effect parts with independent playback (`independent=true`) advance on their own elapsed time, not on the parent's frame. Their own clock does not run backwards, and their accumulated time at an arbitrary parent frame is not uniquely determined, so they are not drawn correctly under the parent's reverse playback or seeking. They do follow forward frame skips.

If you use an animation that contains independent playback with reverse playback or seeking, tell your Player's users that those children are drawn correctly only during forward playback.

→ [Instance Parts §3](../40_parts/50_instance.md#3-independent-playback)

## 4. Seeking does not fire the events of the frames in between

When you move the playback position with `ss_runtime_set_frame_no`, the events (user data, signal, audio) between the origin and the destination are not fired.

→ [Events §3](../30_core/30_events.md#3-which-frames-are-reported)

## 5. The Brain does not validate the ssab

For processing speed and binary size, the Brain does not validate the structure of the input ssab. Passing a corrupted or crafted ssab can make it read out-of-bounds memory and crash. If your Player receives an ssab from the network or from user input, validate it before passing it to the Brain.

→ [Loading and Initialization §2](../30_core/10_initialization.md#2-validating-an-ssab-before-passing-it)

## 6. The Player keeps the bytes of a borrowed ssab alive

A resource created with `ss_resource_create_borrow` refers directly to the ssab bytes in the Player's memory. Do not free those bytes until the resource itself, and every Context and effect slot that refers to it, has been destroyed.

Resources and Contexts can be destroyed in any order. A resource is reference-counted, and calling `ss_resource_destroy` while a Context has it bound does not free it.

→ [Loading and Initialization §1](../30_core/10_initialization.md#1-resource-and-context)

## 7. ssab in embedded mode

The mode that embeds assets in the ssab has these constraints:

- Assets are stored keyed by the file paths written in the `sspj` and `ss*e` files. If the same file path appears more than once, the keys collide, so make sure no asset path in the project is duplicated.
- Only the assets the animation uses are embedded. Another ssab referenced as an external instance is not embedded, so supply that ssab file separately.

→ [External Resources and Textures §4](../50_features/30_external_resources.md#4-referencing-external-ssabs)

## 8. Animation mixing

- Only animations within the same ssab can be stacked.
- Discrete attributes such as cell, parts color and hide follow track 0's main animation, and switch to the incoming one when a crossfade on track 0 begins.
- The phases of sources with different lengths are not synchronized.
- There is no per-part mask. The range a track affects is the range its animation has keys on.
- Instance and Effect parts are not mixed. Their slots belong to the parts, not to an animation, so a crossfade does not set them up again, and where the outgoing and incoming animations key such a part on the same frame, it carries on with the outgoing animation's setting.

→ [Animation Mixing §9](../50_features/10_animation_mixing.md#9-constraints)

## 9. Audio cannot play during backward playback

Many audio APIs do not support playing audio in reverse, so do not play sounds while playback is moving backward. The events themselves arrive whatever the direction.

→ [Audio §2](../50_features/50_audio.md#2-conditions-for-playing)

## 10. A skinned mesh part cannot be followed by its transform

A mesh part bound to bones is drawn from the world-space vertices the bones deform ([Mesh](../40_parts/20_mesh.md)). The part's own transform, which `partTransform` returns, does not move with those vertices: it stays where the part's own keys put it, usually at its setup position near the character's root. Part following that reads it puts the follower there, not on the visible art. Follow a null or bone part placed at that spot instead; the artist adds one in SpriteStudio.

→ [Player API Conventions §9](../20_design/30_api_conventions.md#9-reading-a-part)

## 11. Parts are drawn in draw priority order only

SpriteStudio's animation settings include a mode that orders parts by their Z position. The ssab does not carry this setting, and the Brain orders the parts of every animation by draw priority, so an animation set to order by Z is drawn in a different order than in SpriteStudio. A Player cannot correct this: the artist sets the animation back to ordering by priority in SpriteStudio and sets the draw priorities. Tell your Player's users so.

→ [Render Loop §2](../30_core/40_render_loop.md#2-drawing-with-drawbatch)

## 12. Soft masks behave as ordinary masks

A soft mask in SpriteStudio uses the mask's alpha gradient as it is, so the edge of the masked area is gradual. The ssab does not carry the soft mask setting, and the Brain treats a soft mask as an ordinary mask: the edge is cut at the cutout threshold and comes out hard.

→ [Mask §2-5](../40_parts/40_mask.md#2-5-cutout-threshold)

## 13. Events of instance children are not notified

A Player does not notify the user data, signal and audio keys placed in an instance part's child animation. SpriteStudio plays a child's audio too, so a sound heard in SpriteStudio is silent in the Player. Tell your Player's users to place the keys they need in the parent animation.

→ [Events §5](../30_core/30_events.md#5-events-of-instance-children)

---
[Back to contents](../README.md)

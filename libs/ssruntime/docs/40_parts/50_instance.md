> [日本語](./50_instance.ja.md) | **English**

# Instance Parts

An instance part plays another animation (a child animation) as a component. The Player keeps a child Context and a slot for each instance part, and advances the child every frame with `ss_instance_slot_step`. The slot decides when to start the child, which frame to show, and how to handle loops and independent playback. The Player prepares the child, draws the child, and does the work of the host that owns the child (notifications and so on).

## 1. Preparing the child

After loading an animation, find every instance part (`PartTypeInstance`) among the ssab's parts, and prepare the following for each.

1. **Find the referenced ssab.** `PartTypeInstance`'s `ref_anime_pack` (`ref_anime_pack_hash`) is the referenced ssab, and `ref_anime_name` (`ref_anime_name_hash`) is the animation in it. The reference is either the part's own ssab or another ssab ([External Resources and Textures §4](../50_features/30_external_resources.md#4-referencing-external-ssabs)).
2. **Create the child Context.** Bind the referenced ssab's resource, and set up the child animation with `ss_runtime_setup_animation_by_hash(child_ctx, ref_anime_name_hash)`. Do not play it yet: it starts when the slot meets its first key ([§2](#2-advancing-the-child-with-the-slot)).
3. **Create the slot** with `ss_instance_slot_create()`. The slot holds no resource; it works on the child Context it receives every frame.

The child is also a Player, so if the child animation has instance parts or effect parts, prepare them the same way inside the child. When a part references its own ssab, the child has the same instance part, so preparing every child up front never ends.

## 2. Advancing the child with the slot

```cpp
// Every frame, after the parent's update, for every instance part
for (InstanceChild& c : instance_children) {
    const ss_event_instance_info info = ss_runtime_get_active_event_instance(ctx, c.part_index);

    const ss_instance_step_result r = ss_instance_slot_step(
        c.slot, info, c.child_ctx,
        parent_frame_no,        // the parent's playhead
        slot_delta_seconds,     // elapsed time (seconds); 0 unless the parent is playing (§3-1)
        parent_looped);         // the parent's ss_runtime_just_looped

    if (r.transitioned) {
        // The slot configured the child for the new key (section, direction, loop count);
        // starting it is the host's. Start it on the frame it shows, which is not the start
        // of that section for a child that follows the parent's frame.
        ss_runtime_play_with_start_frame(c.child_ctx, r.child_frame_no);
        reset_slots(*c.child);   // start the slots inside the child over too (§6)
        c.child->on_started();   // the host work that comes with the child starting (notifications and so on)
    }
    c.visible = r.visible;
    c.frame_no = r.child_frame_no;   // the transition tick included
    c.looped = r.child_looped;
    c.speed = ss_instance_slot_get_speed(c.slot);   // scales the grandchildren's elapsed time (§4)
}
```

`InstanceChild` is the struct the Player keeps for each instance part (the child Context, the slot and the child Player).

**The elapsed time of `ss_instance_slot_step` is in seconds.** Note that this differs from `ss_runtime_update`, which takes milliseconds.

| Return value | Meaning |
| :--- | :--- |
| `visible` | Whether to draw the child in this frame |
| `transitioned` | The slot met a new key and configured the child for it. **The slot does not start the child: call `ss_runtime_play_with_start_frame` on it with `child_frame_no`**, or an independently played child never advances. **Reset the slots inside the child too** (§6) |
| `child_frame_no` | The frame number to draw the child at. **It includes a fraction. Use it without rounding** ([Playback Control §6-2](../30_core/20_playback_control.md#6-2-do-not-discard-the-fraction)). **Use it on a `transitioned` tick too.** An independently played child starts at its section's first frame for the direction; the value of a child that follows the parent's frame (a child without independent playback) follows the parent. Starting the child with `ss_runtime_play` instead puts such a child back at its section start for that tick, and its own instances and effects with it |
| `child_looped` | An independently played child completed one cycle (§4) |
| `independent` | Whether the child plays independently |

**Do not advance the child's clock from `draw_order`.** Hidden instance parts are not in `draw_order`, so if you `step` while walking `draw_order`, the clock of an independently played child stops while it is hidden, and when it is shown again it lags by the time it was stopped. **Enumerate every instance part from the ssab, keep a slot per part, and `step` every one of them every frame.** Use `draw_order` and `visible` only to decide whether to draw and in what order.

## 3. Independent playback

Instance parts and effect parts have an "independent playback" setting, which advances on the part's own elapsed time regardless of the parent's frame or playback speed (an effect part still follows the frame-rate override, [Effect Parts §2](./60_effect.md#2-arguments-of-ss_effect_slot_step)). **It advances only while the parent is playing** (§3-1). `ss_instance_slot_is_independent` / `ss_effect_slot_is_independent` tells you whether a part plays independently (for an instance part, `independent` in the return value of `ss_instance_slot_step` does too).

- Only **explicitly placed playback keys** (`EventInstance` / `EventEffect`) can start or restart independent playback. When the current frame has no explicit key (for example, when none was placed at the start of the animation), the Brain uses an implicit key that starts from frame 0, but an independently played child does not restart on this implicit key, even when the parent loops.
- **Passing the same key again does not restart playback.** The slot remembers the key that last started playback; it ignores that key when a parent loop brings it back, and restarts only for a different key. So a setup of independent playback, a finite length and a single explicit key plays **only once**, however many times the parent loops (the same holds after it disappears at the end of its life). To make it appear periodically, either turn off independent playback so that it follows the parent's frame, or make the effect itself loop infinitely.

All of these decisions are made inside the slot. The Player only needs to act on `step`'s return values.

An independently played child does not follow the parent's reverse playback or seeking ([Limitations §3](../10_introduction/20_limitations.md#3-independent-playback-parts-do-not-follow-reverse-playback-or-seeking)).

### 3-1. Advance only while the parent is playing

**While the parent is paused, stopped or finished, pass `step` an elapsed time of 0.** In SpriteStudio's preview too, independently played children stop when the parent does. A slot does not look at the parent's playback state and advances the child by whatever elapsed time it is given, so stopping it is the Player's job.

```cpp
// Every frame. Read whether the parent is playing before the update
const bool parent_playing = ss_runtime_is_playing(ctx) && !ss_runtime_is_pausing(ctx);
const float parent_frame_no = ss_runtime_update(ctx, delta_seconds * 1000.0f);

// Pass this to the step of every slot, instance parts and effect parts alike
const float slot_delta_seconds = parent_playing ? delta_seconds : 0.0f;
```

| The parent's state | Independently played child | When it moves again |
| :--- | :--- | :--- |
| Paused (`ss_runtime_pause`) | Stops where it is | `ss_runtime_resume` carries on from where it stopped |
| Stopped (`ss_runtime_stop`) | Stops where it is | `ss_runtime_play` starts it over together with the parent (§6) |
| Finished (its configured number of loops has played) | Stops where it is | The same as stopped |

- **Even while the parent is not playing, call `step` on every tick you run.** When a seek moves the parent's frame meanwhile, a child that follows the parent's frame follows it, and an independently played child starts over if the seek reaches a different key. A tick that only redraws for a seek or a part override passes 0 as well.
- **Read whether the parent is playing before `ss_runtime_update`.** The elapsed time of the tick the parent finishes on goes to the children too. Read after the `update`, the children alone do not advance on that tick.
- **Only the top-level animation decides.** Pass the grandchildren the elapsed time of §4 and the 0 carries through. Do not decide from `ss_runtime_is_playing` on a child Context: a child that follows the parent's frame holds no playback state (§7).
- With animation mixing, `ss_runtime_is_playing` is the state of track 0. Once track 0 finishes, independently played children stop even if other tracks keep moving.

## 4. What to pass to the child

When the child advances its own instance parts and effect parts (when it advances the grandchildren), pass it the following from the parent.

| Value | How to pass it |
| :--- | :--- |
| The parent's playhead | Pass `r.child_frame_no` as the parent's playhead from the child's point of view |
| Whether the parent looped | Pass `r.child_looped`. An independently played child runs on its own elapsed time, not the parent's, so for the grandchild "the parent looped" is this value, not the parent animation's `ss_runtime_just_looped`. If you forget to pass it, the grandchild's playback key is not restarted when the child loops, and it does not play from the second cycle on |
| Elapsed time | The elapsed time passed to the child's `ss_instance_slot_step` (§3-1), multiplied by the absolute value of the speed `ss_instance_slot_get_speed` reads after it. The child runs at that speed, so the grandchildren run at that speed too. Passing the same value as the child's makes the grandchildren alone run at a different rate under a key whose speed is not 1. Do not use `speed` in `ss_event_instance_info`. When the parent goes back before an independent child's first explicit key, that holds the implicit key's 1, but the slot ignores the implicit key and keeps running the child at the previous key's speed (§3), so the grandchildren alone run at a different rate. The child's own `ss_instance_slot_step` takes the elapsed time without the speed (the slot applies it itself) |
| Sub-frame setting | Pass the child the same setting as the parent. Pass it both when the parent's setting changes and when the child is created. Otherwise the parent moves smoothly while only the child moves in whole frames |
| Mask settings | Pass the composed settings ([Mask §2-6](./40_mask.md#2-6-composing-mask-settings-through-an-instance)) |

## 5. Drawing the child

Draw the child at the DrawBatch (`kind == Instance`) that comes at the instance part's position in `draw_order`.

- Build the child's FrameData by calling `ss_runtime_get_frame_data(child_ctx, frame)` on the child Context. `frame` is `r.child_frame_no`, or `ss_runtime_get_whole_frame_no(child_ctx)` if you do not use sub-frames ([Playback Control §6](../30_core/20_playback_control.md#6-sub-frames)).
- The child's world matrices are values within the child animation. **Multiply by the instance part's world matrix as the root transform of the whole child.**
- **Multiply the whole child by the instance part's opacity (`PartState.alpha`).** The child is a separate Context, so the Brain does not pass the parent's opacity to the child. **Do not apply the instance part's own part color to the child.** Opacity is the only thing passed down.
- Do not draw the child when `visible` is false, or when the instance part is hidden and has no DrawBatch.
- Part overrides do not reach inside the child ([Part Overrides §3-3](../50_features/20_part_overrides.md#3-3-visibility-override)).

## 6. Restarting playback

In these two cases, **reset slots to their initial state with `ss_instance_slot_reset` / `ss_effect_slot_reset`.**

- **When you replay the parent from the start with `play`.** Reset every slot, and the slots inside children recursively too.
- **When a slot starts its child (`transitioned`).** The child starts over from its section's start, so reset the slots inside the child (the grandchild instances and the child's effects) recursively. Do not reset the slot that started the child.

A slot remembers the key that last started playback (§3). If you do not reset it, the first key after the restart is treated as "the same key as last time", and independently played children and effects do not start. If you do not reset them when the child starts, the child starts over from its section's start while the grandchildren and the child's effects carry on from where they were, instead of starting with it.

```cpp
// Reset the slots in a Player, and in its children recursively.
// reset_slots, Player and EffectChild are the Player's own
void reset_slots(Player& p) {
    for (EffectChild& e : p.effect_children) {
        ss_effect_slot_reset(e.slot);
    }
    for (InstanceChild& c : p.instance_children) {
        ss_instance_slot_reset(c.slot);
        reset_slots(*c.child);
    }
}
```

## 7. The child ending and looping

For an **independently played child**, the slot advances the child Context by time, so you can use the ordinary playback API on the child Context as is.

```cpp
if (ss_runtime_is_finished(c.child_ctx)) { /* the child has finished its configured number of loops */ }
```

`ss_runtime_is_finished` is a state, so detect its rising edge and notify as in [Playback Control §7](../30_core/20_playback_control.md#7-detecting-loops-and-the-end). Reset the previous value used for edge detection (the equivalent of `prev_finished` in Playback Control §7-1) on `r.transitioned`.

**A child that follows the parent's frame (a child without independent playback)** is only seeked from the parent's frame every frame, and holds no playback state (`is_playing` or the remaining loops). So `ss_runtime_is_finished` is **always false** for it. Once such a child finishes its configured number of loops, it **stays displayed at its last frame.** If you want to run something when the child ends, express it with a key in the parent animation.

## 8. The child's events

The user data, signal and audio keys of a child animation are not notified to game code ([Events §5](../30_core/30_events.md#5-events-of-instance-children)).

---
[Back to contents](../README.md)

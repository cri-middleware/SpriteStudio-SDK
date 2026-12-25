//! `EffectSlot` tests.

use super::*;
use crate::effect_slot::particle_quad;
use crate::eval::geometry::compute_local_vertices;

/// A 100 x 200 cell whose pivot sits a quarter right and a quarter up of its
/// centre: the quad is the box a Normal part draws that cell in, and the corners
/// the texture's top maps to stay on top in either Y direction.
#[test]
fn a_particle_quad_is_the_normal_part_box_in_both_y_directions() {
    let (vx, vy) = compute_local_vertices((100.0, 200.0), (0.25, 0.25), (0.0, 0.0), (false, false), None);
    assert_eq!((vx[0], vy[0]), (-75.0, 50.0));

    let (xs, ys) = particle_quad(vx[0], vy[0], 100.0, 200.0, 1.0);
    assert_eq!(xs, [-75.0, 25.0, -75.0, 25.0]);
    assert_eq!(ys, [50.0, 50.0, -150.0, -150.0], "Y-up: the top corners are the higher ones");

    let (xs, ys) = particle_quad(vx[0], vy[0], 100.0, 200.0, -1.0);
    assert_eq!(xs, [-75.0, 25.0, -75.0, 25.0]);
    assert_eq!(ys, [-50.0, -50.0, 150.0, 150.0], "Y-down: the top corners are the lower ones");
}

/// A slot stepped with `draw == false` -- its part hidden -- moves its clock
/// and transitions as a drawn one does, so once it draws again it builds the
/// plan of a slot that drew every frame.
#[test]
fn an_undrawn_effect_step_keeps_the_slot_in_step_with_a_drawn_one() {
    prepare();
    let input_buf = std::fs::read(fixture("overall/Effect.ssab")).expect("read pack");
    let ssab_data = SsabData::load_copy(&input_buf).expect("Failed to load SsabData");
    let resource = unsafe { AnimationResource::new(ssab_data.as_slice()) }.expect("Failed to load resource");
    let binary = unsafe { ssab::ssab::ss::format::root_as_ss_anime_binary_unchecked(ssab_data.as_slice()) };
    let effects: Vec<(u32, u32)> = binary.parts().iter().enumerate().filter_map(|(i, p)| p.part_type_as_part_type_effect().map(|e| (i as u32, e.ref_effect_name_hash()))).collect();
    assert!(!effects.is_empty(), "fixture sanity: Effect has effect parts");

    let mut ctx = Context::new();
    ctx.bind_resource(&resource);
    ctx.setup_animation("anime_1").unwrap();
    ctx.play();
    let fps = ctx.get_frame_rate() as f32;
    let dt = 1.0 / fps;
    let new_slots = || effects.iter().map(|&(part, hash)| EffectSlot::new(&resource, hash, part ^ hash).expect("effect slot")).collect::<Vec<_>>();
    let (mut drawn, mut hidden) = (new_slots(), new_slots());
    let (mut compared, mut independent) = (0, false);
    for f in 0..120 {
        let frame = ctx.update(dt * 1000.0);
        let looped = ctx.just_looped();
        // Hidden from frame 10 to 49, as a part keyed hidden or force-hidden is.
        let draw = !(10..50).contains(&f);
        for (k, &(part, _)) in effects.iter().enumerate() {
            let ev = ctx.get_active_effect_event(part);
            independent |= ev.independent;
            let a = drawn[k].step(ev, frame, dt, fps, looped, false, 2, true);
            let a_plan = if a.visible { unsafe { std::slice::from_raw_parts(a.draw_plan_buf, a.draw_plan_len) }.to_vec() } else { Vec::new() };
            let b = hidden[k].step(ev, frame, dt, fps, looped, false, 2, draw);
            if !draw {
                assert!(!b.visible, "an undrawn step builds nothing (frame {f}, part {part})");
                continue;
            }
            assert_eq!(a.visible, b.visible, "frame {f}, part {part}");
            if b.visible {
                assert_eq!(a_plan.as_slice(), unsafe { std::slice::from_raw_parts(b.draw_plan_buf, b.draw_plan_len) }, "frame {f}, part {part}");
                if f >= 50 {
                    compared += 1;
                }
            }
        }
    }
    assert!(independent, "fixture sanity: anime_1 plays an effect independently");
    assert!(compared > 0, "fixture sanity: effects draw after the hidden stretch");
}

/// A crossfade can swap a key for one on the same frame that differs only in
/// `independent`. The effect carries on from where it is, as an instance child
/// does: turned independent while the parent plays on, it draws what it would
/// have drawn still synced.
#[test]
fn an_effect_that_turns_independent_carries_on_from_where_it_is() {
    prepare();
    let input_buf = std::fs::read(fixture("overall/Effect.ssab")).expect("read pack");
    let ssab_data = SsabData::load_copy(&input_buf).expect("Failed to load SsabData");
    let resource = unsafe { AnimationResource::new(ssab_data.as_slice()) }.expect("Failed to load resource");
    let binary = unsafe { ssab::ssab::ss::format::root_as_ss_anime_binary_unchecked(ssab_data.as_slice()) };
    let hash = binary.parts().iter().find_map(|p| p.part_type_as_part_type_effect().map(|e| e.ref_effect_name_hash())).expect("fixture sanity: Effect has an effect part");

    const FPS: f32 = 60.0;
    let step = |slot: &mut EffectSlot<'_>, independent, frame: i32| {
        let ev = crate::types::ss_effect_event_info { event_frame: 0, start_time: 0, speed: 1.0, independent, is_synthetic_default: false };
        let r = slot.step(ev, frame as f32, 1.0 / FPS, FPS, false, false, 2, true);
        if r.visible { unsafe { std::slice::from_raw_parts(r.draw_plan_buf, r.draw_plan_len) }.to_vec() } else { Vec::new() }
    };
    let mut synced = EffectSlot::new(&resource, hash, 1).expect("effect slot");
    let mut turned = EffectSlot::new(&resource, hash, 1).expect("effect slot");
    let mut plans = Vec::new();
    for frame in 0..20 {
        let expected = step(&mut synced, false, frame);
        assert_eq!(step(&mut turned, frame >= 10, frame), expected, "frame {frame}");
        plans.push(expected);
    }
    assert!(turned.is_independent());
    assert!(!plans[10].is_empty() && plans[10] != plans[0], "fixture sanity: a restart at frame 10 would show");
}

/// Moving backward the parent is on the key's frame until it reaches the one
/// before, so the key is the active one while the playhead is already below it.
#[test]
fn a_synced_effect_shows_until_a_backward_parent_has_left_its_key() {
    prepare();
    let input_buf = std::fs::read(fixture("overall/Effect.ssab")).expect("read pack");
    let ssab_data = SsabData::load_copy(&input_buf).expect("Failed to load SsabData");
    let resource = unsafe { AnimationResource::new(ssab_data.as_slice()) }.expect("Failed to load resource");
    let binary = unsafe { ssab::ssab::ss::format::root_as_ss_anime_binary_unchecked(ssab_data.as_slice()) };
    let hash = binary.parts().iter().find_map(|p| p.part_type_as_part_type_effect().map(|e| e.ref_effect_name_hash())).expect("fixture sanity: Effect has an effect part");

    let mut slot = EffectSlot::new(&resource, hash, 1).expect("effect slot");
    let mut plan = |parent_frame: f32| {
        let ev = crate::types::ss_effect_event_info { event_frame: 20, start_time: 10, speed: 1.0, independent: false, is_synthetic_default: false };
        let r = slot.step(ev, parent_frame, 1.0 / 60.0, 60.0, false, false, 2, true);
        if r.visible { unsafe { std::slice::from_raw_parts(r.draw_plan_buf, r.draw_plan_len) }.to_vec() } else { Vec::new() }
    };
    let on_key = plan(20.0);
    assert!(!on_key.is_empty(), "fixture sanity: the effect shows on its key");
    assert!(plan(20.5) != on_key, "fixture sanity: and moves on from it");
    assert_eq!(plan(19.5), on_key);
    assert_eq!(plan(19.01), on_key);
    assert!(plan(19.0).is_empty(), "the key is not reached yet on the frame before it");
}

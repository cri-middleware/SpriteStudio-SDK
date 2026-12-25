//! Event tests: which sources fire the events a frame passes.

use super::*;

#[test]
fn test_event_collection_integration() {
    prepare();
    let data = std::fs::read(fixture("overall/UserData.ssab")).expect("Failed to read test ssab file");

    let ssab_data = SsabData::load_copy(&data).unwrap();
    let resource = unsafe { AnimationResource::new(ssab_data.as_slice()) }.unwrap();

    let mut ctx = Context::new();
    ctx.bind_resource(&resource);

    let anim_name = resource.get_animation_names().first().cloned().expect("No animations found in SSAB");
    ctx.setup_animation(&anim_name).unwrap();
    ctx.play();

    // Advance by 15 frames (0 -> 15)
    let interval = 1000.0 / 30.0;
    ctx.update(interval * 15.0);

    let events = ctx.get_passed_event_indices();
    assert!(!events.is_empty(), "Should have collected at least one event");

    // Advance further to cover the whole animation
    ctx.update(interval * 100.0);
    let events = ctx.get_passed_event_indices();
    assert!(!events.is_empty(), "Should have collected events");
    assert!(events.iter().any(|&e| e > 0), "Should have collected at least one event with index > 0");
}

/// Only track 0's animation fires by default, even when another track holds
/// a single source at full weight; that source fires once it opts in.
#[test]
fn an_overlay_fires_events_only_once_it_opts_in() {
    prepare();
    let data = std::fs::read(fixture("overall/UserData.ssab")).expect("Failed to read UserData.ssab");
    let ssab_data = SsabData::load_copy(&data).unwrap();
    let resource = unsafe { AnimationResource::new(ssab_data.as_slice()) }.unwrap();
    let anim_name = resource.get_animation_names().first().cloned().expect("No animations found in SSAB");

    let run = |opt_in: bool| -> (u32, Vec<u32>) {
        let mut ctx = Context::new();
        ctx.bind_resource(&resource);
        ctx.setup_animation(&anim_name).unwrap();
        ctx.play();
        ctx.set_track_animation(1, &anim_name).unwrap();
        let overlay = ctx.get_track_main_source(1).unwrap();
        if opt_in {
            ctx.set_source_event_threshold(overlay, 1.0).unwrap();
        }
        let mut fired = Vec::new();
        for _ in 0..120 {
            ctx.update(1000.0 / 30.0);
            fired.extend_from_slice(ctx.get_passed_event_source_handles());
        }
        (overlay, fired)
    };

    let (overlay, fired) = run(false);
    assert!(!fired.is_empty(), "fixture sanity: track 0 fires events");
    assert!(!fired.contains(&overlay), "the overlay fired without opting in");

    let (overlay, fired) = run(true);
    assert!(fired.contains(&overlay), "the overlay did not fire after opting in");
}

/// The outgoing side of a crossfade is silent by default from the moment
/// the fade begins, and with the track's outgoing threshold at 0.5 it fires
/// through the first half of the fade and no further.
#[test]
fn the_outgoing_side_fires_by_its_track_s_threshold() {
    prepare();
    let data = std::fs::read(fixture("overall/UserData.ssab")).expect("Failed to read UserData.ssab");
    let ssab_data = SsabData::load_copy(&data).unwrap();
    let resource = unsafe { AnimationResource::new(ssab_data.as_slice()) }.unwrap();
    let anim_name = resource.get_animation_names().first().cloned().expect("No animations found in SSAB");

    // The progress at each tick the outgoing source fired, and whether the
    // incoming one fired at all.
    let run = |threshold: Option<f32>| -> (Vec<f32>, bool) {
        let mut ctx = Context::new();
        ctx.bind_resource(&resource);
        ctx.setup_animation(&anim_name).unwrap();
        if let Some(t) = threshold {
            ctx.set_track_outgoing_event_threshold(0, t).unwrap();
        }
        ctx.play();
        let outgoing = ctx.get_track_main_source(0).unwrap();
        ctx.crossfade(0, &anim_name, 4000.0).unwrap();
        let incoming = ctx.get_track_main_source(0).unwrap();
        let (mut out_at, mut incoming_fired) = (Vec::new(), false);
        for _ in 0..119 {
            ctx.update(1000.0 / 30.0);
            let progress = ctx.get_track_fade_progress(0).unwrap();
            if ctx.get_passed_event_source_handles().contains(&outgoing) {
                out_at.push(progress);
            }
            incoming_fired |= ctx.get_passed_event_source_handles().contains(&incoming);
        }
        (out_at, incoming_fired)
    };

    let (out_at, incoming_fired) = run(None);
    assert!(incoming_fired, "fixture sanity: the incoming animation fires");
    assert!(out_at.is_empty(), "the outgoing side fired by default, at {out_at:?}");

    let (out_at, _) = run(Some(0.5));
    assert!(!out_at.is_empty(), "the outgoing side never fired at 0.5");
    assert!(out_at.iter().all(|&p| p <= 0.5 + 1e-4), "it fired past half way: {out_at:?}");
}

#[test]
fn track_outgoing_event_threshold_round_trips() {
    let ssab = load_ringo_resource();
    let resource = unsafe { AnimationResource::new(ssab.as_slice()) }.expect("Failed to load resource");
    let (mut ctx, _) = ringo_ctx(&resource, "walk");
    assert_eq!(ctx.get_track_outgoing_event_threshold(0), Some(f32::INFINITY), "silent by default");
    ctx.set_track_outgoing_event_threshold(0, 0.5).unwrap();
    ctx.setup_animation("run").unwrap();
    assert_eq!(ctx.get_track_outgoing_event_threshold(0), Some(0.5), "track 0 keeps it across a setup");
    assert_eq!(ctx.get_track_outgoing_event_threshold(3), None);
}

/// What an update collected reads against the animation that fired it, and a
/// source handle comes to name another one, so the events go with the animation.
#[test]
fn setting_up_binding_or_resetting_drops_the_collected_events() {
    prepare();
    let data = std::fs::read(fixture("overall/UserData.ssab")).expect("read pack");
    let ssab_data = SsabData::load_copy(&data).unwrap();
    let resource = unsafe { AnimationResource::new(ssab_data.as_slice()) }.unwrap();
    let name = resource.get_animation_names().first().cloned().expect("an animation");
    let played = || {
        let mut ctx = Context::new();
        ctx.bind_resource(&resource);
        ctx.setup_animation(&name).unwrap();
        ctx.play();
        ctx.update(1000.0);
        assert!(!ctx.get_passed_event_indices().is_empty(), "fixture sanity: the update passes events");
        ctx
    };

    let mut ctx = played();
    ctx.setup_animation(&name).unwrap();
    assert!(ctx.get_passed_event_indices().is_empty(), "setup_animation");
    assert!(ctx.get_passed_event_source_handles().is_empty(), "setup_animation");

    let mut ctx = played();
    ctx.bind_resource(&resource);
    assert!(ctx.get_passed_event_indices().is_empty(), "bind_resource");
    assert!(ctx.get_passed_event_source_handles().is_empty(), "bind_resource");

    let mut ctx = played();
    ctx.reset();
    assert!(ctx.get_passed_event_indices().is_empty(), "reset");
    assert!(ctx.get_passed_event_source_handles().is_empty(), "reset");
}

#[test]
fn a_reset_context_is_neither_playing_nor_held() {
    prepare();
    let data = std::fs::read(fixture("overall/UserData.ssab")).expect("read pack");
    let ssab_data = SsabData::load_copy(&data).unwrap();
    let resource = unsafe { AnimationResource::new(ssab_data.as_slice()) }.unwrap();
    let mut ctx = Context::new();
    ctx.bind_resource(&resource);
    let name = resource.get_animation_names().first().cloned().expect("an animation");
    ctx.setup_animation(&name).unwrap();
    ctx.play();
    ctx.pause();
    assert!(ctx.is_clock_playing() && ctx.is_clock_pausing(), "fixture sanity");

    ctx.reset();
    assert!(!ctx.is_clock_playing(), "playing");
    assert!(!ctx.is_clock_pausing(), "held");
}

/// A seek on a stopped character is reported by the next update, which moves
/// nothing: what a Player that skips ticks while stopped has to run to report one.
#[test]
fn a_seek_while_stopped_is_reported_by_the_next_update() {
    prepare();
    let data = std::fs::read(fixture("overall/UserData.ssab")).expect("read pack");
    let ssab_data = SsabData::load_copy(&data).unwrap();
    let resource = unsafe { AnimationResource::new(ssab_data.as_slice()) }.unwrap();
    let name = resource.get_animation_names().first().cloned().expect("an animation");
    let events = resource.animations()[0].events.expect("fixture sanity: the animation has events");
    let (index, key) = events.iter().enumerate().find(|(_, e)| e.frame_index() > 0).expect("fixture sanity: a key past frame 0");

    let mut ctx = Context::new();
    ctx.bind_resource(&resource);
    ctx.setup_animation(&name).unwrap();
    let frame = key.frame_index() as f32;
    ctx.set_frame_no(frame);
    assert_eq!(ctx.update(1000.0), frame, "a stopped clock moves nothing");
    assert_eq!(ctx.get_passed_event_indices(), [index as i32]);
    ctx.update(1000.0);
    assert!(ctx.get_passed_event_indices().is_empty(), "reported once");

    // The same once it has played and been stopped.
    ctx.play();
    ctx.update(1000.0);
    ctx.stop();
    ctx.set_frame_no(frame);
    assert_eq!(ctx.update(1000.0), frame);
    assert_eq!(ctx.get_passed_event_indices(), [index as i32]);
}

/// A start is reported once, by the first update the clock runs in. Held or
/// stopped at once, an animation shows the frame it starts on without firing it.
#[test]
fn a_start_is_reported_once_the_clock_runs() {
    prepare();
    let data = std::fs::read(fixture("overall/UserData.ssab")).expect("read pack");
    let ssab_data = SsabData::load_copy(&data).unwrap();
    let resource = unsafe { AnimationResource::new(ssab_data.as_slice()) }.unwrap();
    let name = resource.get_animation_names().first().cloned().expect("an animation");
    let events = resource.animations()[0].events.expect("fixture sanity: the animation has events");
    let (index, key) = events.iter().enumerate().find(|(_, e)| e.frame_index() > 0).expect("fixture sanity: a key past frame 0");
    let (index, frame) = (index as i32, key.frame_index() as f32);
    let started = || {
        let mut ctx = Context::new();
        ctx.bind_resource(&resource);
        ctx.setup_animation(&name).unwrap();
        ctx.play_with_start_frame(frame);
        ctx
    };
    let hold = |ctx: &mut Context<'_>, how: &str| {
        for _ in 0..3 {
            assert_eq!(ctx.update(1000.0), frame, "{how}: nothing moves");
            assert!(ctx.get_passed_event_indices().is_empty(), "{how}: the start frame fired");
        }
    };

    let mut ctx = started();
    ctx.pause();
    hold(&mut ctx, "held");
    ctx.resume();
    ctx.update(0.0);
    assert_eq!(ctx.get_passed_event_indices(), [index], "resume brings the start");
    ctx.update(0.0);
    assert!(ctx.get_passed_event_indices().is_empty(), "reported once");

    // A start already reported does not come back with a later hold.
    ctx.pause();
    ctx.update(0.0);
    ctx.resume();
    ctx.update(0.0);
    assert!(ctx.get_passed_event_indices().is_empty(), "a later hold brought the start back");

    let mut ctx = started();
    ctx.stop();
    hold(&mut ctx, "stopped");
    ctx.resume();
    hold(&mut ctx, "stopped and resumed");
    ctx.play_with_start_frame(frame);
    ctx.update(0.0);
    assert_eq!(ctx.get_passed_event_indices(), [index], "the next play reports its own start, and only that");

    // A seek is reported where it lands, held or not, and takes the place of
    // the start that was waiting.
    let mut ctx = started();
    ctx.pause();
    ctx.update(0.0);
    ctx.set_frame_no(frame);
    ctx.update(0.0);
    assert_eq!(ctx.get_passed_event_indices(), [index], "a seek while held");
    ctx.resume();
    ctx.update(0.0);
    assert!(ctx.get_passed_event_indices().is_empty(), "the start came after the seek");
}

/// An animation laid while the character is held starts when the hold is
/// lifted, wherever its track's sync starts it.
#[test]
fn an_animation_laid_while_held_reports_its_start_once_the_clock_runs() {
    prepare();
    let data = std::fs::read(fixture("overall/UserData.ssab")).expect("read pack");
    let ssab_data = SsabData::load_copy(&data).unwrap();
    let resource = unsafe { AnimationResource::new(ssab_data.as_slice()) }.unwrap();
    let name = resource.get_animation_names().first().cloned().expect("an animation");

    for sync in [TrackSync::Free, TrackSync::Start] {
        for stopped in [false, true] {
            let mut ctx = Context::new();
            ctx.bind_resource(&resource);
            ctx.setup_animation(&name).unwrap();
            ctx.play();
            ctx.update(0.0);
            if stopped {
                ctx.stop()
            } else {
                ctx.pause()
            }
            ctx.set_track_sync(1, sync).unwrap();
            ctx.set_track_animation(1, &name).unwrap();
            let overlay = ctx.get_track_main_source(1).unwrap();
            let passed = |ctx: &Context<'_>| ctx.instance().sources[overlay as usize].controller.get_passed_frames().to_vec();

            ctx.update(1000.0);
            assert!(passed(&ctx).is_empty(), "{sync:?}, stopped {stopped}: reported before the clock ran");
            if stopped {
                ctx.play()
            } else {
                ctx.resume()
            }
            ctx.update(0.0);
            assert_eq!(passed(&ctx), [0], "{sync:?}, stopped {stopped}: the start once the clock runs");
        }
    }
}

/// With frame skip off, the time a late update leaves over is played out frame by
/// frame, but only while the character's clock runs.
#[test]
fn a_held_clock_plays_out_no_time_a_fixed_playback_owes() {
    prepare();
    let data = std::fs::read(fixture("overall/UserData.ssab")).expect("read pack");
    let ssab_data = SsabData::load_copy(&data).unwrap();
    let resource = unsafe { AnimationResource::new(ssab_data.as_slice()) }.unwrap();
    let name = resource.get_animation_names().first().cloned().expect("an animation");
    type Hold<'a> = (&'static str, fn(&mut Context<'a>));
    let holds: [Hold; 2] = [("pause", |ctx| ctx.pause()), ("stop", |ctx| ctx.stop())];
    for (how, hold) in holds {
        let mut ctx = Context::new();
        ctx.bind_resource(&resource);
        ctx.setup_animation(&name).unwrap();
        ctx.set_skip_frames(false);
        ctx.play();
        assert_eq!(ctx.update(1000.0), 1.0);
        hold(&mut ctx);
        for _ in 0..5 {
            assert_eq!(ctx.update(1000.0), 1.0, "{how}");
        }
        ctx.play();
        assert_eq!(ctx.update(0.0), 0.0, "{how}, then play: nothing is owed any more");
    }
}

//! A pen's pressure reaches the Brush stroke as the frame's touch force, which is how
//! craft-tablet's adapter (and winit, for a Windows Ink pen) hands it over.

use crate::app::{App, Drag, Tool};
use egui::{Event, Modifiers, PointerButton, Pos2, Rect, TouchDeviceId, TouchId, TouchPhase, vec2};

/// The Brush's samples after a drag across the stage, each move carrying `force` when given.
fn stroke(force: Option<f32>) -> Vec<Option<f32>> {
    let ctx = egui::Context::default();
    let mut app =
        App::with_context(&ctx, anicraft_engine::Session::new(anicraft_engine::doc::sample::demo()), Some(std::path::PathBuf::from("unused.png")));
    app.tool = Tool::Brush;
    let mut t = 0.0;
    let mut frame = |app: &mut App, events: Vec<Event>| {
        t += 0.05;
        let input =
            egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1600.0, 940.0))), time: Some(t), events, ..Default::default() };
        ctx.run_ui(input, |ui| app.frame(ui)).textures_delta.clear();
    };
    for _ in 0..3 {
        frame(&mut app, Vec::new());
    }
    let a = app.stage_cache.canvas.center();
    // A move of a touch egui never saw start, as the adapter sends it.
    let pen = |pos: Pos2| force.map(|f| Event::Touch { device_id: TouchDeviceId(7), id: TouchId(0), phase: TouchPhase::Move, pos, force: Some(f) });
    let button = |pos, pressed| Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE };
    frame(&mut app, [Some(Event::PointerMoved(a)), pen(a)].into_iter().flatten().collect());
    frame(&mut app, [Some(button(a, true)), pen(a)].into_iter().flatten().collect());
    for i in 1..=4 {
        let p = a + vec2(30.0, 18.0) * i as f32;
        frame(&mut app, [Some(Event::PointerMoved(p)), pen(p)].into_iter().flatten().collect());
    }
    assert_eq!(app.drag, Drag::Brush, "the press began a stroke");
    app.brush_samples.iter().map(|(_, p)| *p).collect()
}

#[test]
fn a_pens_pressure_reaches_the_brush_stroke() {
    let light = stroke(Some(0.2));
    assert!(light.len() > 1, "the drag added samples: {light:?}");
    assert!(light.iter().all(|p| p.is_some_and(|p| p < 0.5)), "every sample has the pen's light pressure: {light:?}");
    let firm = stroke(Some(0.9));
    assert!(firm.iter().all(|p| p.is_some_and(|p| p > 0.5)), "and a firm pen's: {firm:?}");
    let mouse = stroke(None);
    assert!(mouse.iter().all(|p| p.is_none_or(|p| p > 0.2)), "a mouse paints without the pen's pressure: {mouse:?}");
}

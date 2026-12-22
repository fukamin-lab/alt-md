//! Probe: what does `set_visuals(Visuals::light())` at app-creation time do
//! when the OS theme is dark? Run with `cargo test --test theme_probe -- --nocapture`.

use eframe::egui::{Context, RawInput, Theme, Visuals};

fn run_frame(ctx: &Context, system_theme: Option<Theme>) {
    let mut input = RawInput::default();
    input.system_theme = system_theme;
    let mut out = ctx.run_pass(input, |_| {});
    out.textures_delta.clear();
}

#[test]
fn probe_visuals_slot() {
    // Simulate SpikeApp::new: set_visuals is called before any frame,
    // when system_theme has not been delivered yet (None).
    let ctx = Context::default();
    ctx.set_visuals(Visuals::light());
    // First frame arrives with the OS theme = Dark (typical Windows dark mode).
    run_frame(&ctx, Some(Theme::Dark));
    run_frame(&ctx, Some(Theme::Dark));
    let theme = ctx.theme();
    let visuals = ctx.global_style().visuals.clone();
    println!(
        "PROBE set_visuals-at-new: active theme = {theme:?}, panel_fill = {:?}, dark_mode = {}",
        visuals.panel_fill, visuals.dark_mode
    );

    // The proposed fix: force the theme preference to Light.
    let ctx2 = Context::default();
    ctx2.set_theme(eframe::egui::ThemePreference::Light);
    run_frame(&ctx2, Some(Theme::Dark));
    run_frame(&ctx2, Some(Theme::Dark));
    let theme2 = ctx2.theme();
    let visuals2 = ctx2.global_style().visuals.clone();
    println!(
        "PROBE set_theme-Light:   active theme = {theme2:?}, panel_fill = {:?}, dark_mode = {}",
        visuals2.panel_fill, visuals2.dark_mode
    );
}

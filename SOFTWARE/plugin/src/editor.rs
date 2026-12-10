// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The M406B front panel after the 1969 data sheet photograph: THRESHOLD at the top, COMPRESSION with VU / GR
//! atop it, RECOVERY with DE-ESS atop it, the INSERT key and its lamp at the foot (176 units across × 620 down,
//! as the M402B). The concentric pairs share a shaft (user, 2026-12-07), drawn after the 400-series style guide:
//! COMPRESSION the winged ring with the VU / GR key on its shaft; RECOVERY the winged ring with DE-ESS the small knob
//! on it, the dial split, RECOVERY over the top half and DE-ESS round the bottom half.

use crate::plugin::{Params406B, Telemetry};
use nih_plug::prelude::*;
use std::sync::atomic::Ordering;
use std::sync::Arc;
use wbs_panel::egui::{self, Frame};
use wbs_panel::nih_plug_egui::{create_egui_editor, EguiState};
use wbs_panel::{ink, Button, Cap, Dial, Face, Led, Size};

const W: f32 = 176.0;
const LEN: f32 = 620.0;

pub fn default_state() -> Arc<EguiState> {
    EguiState::from_size(236, 806)
}

pub fn create(params: Arc<Params406B>, tel: Arc<Telemetry>) -> Option<Box<dyn Editor>> {
    create_egui_editor(params.editor_state.clone(), (), |_, _| {}, move |ctx, setter, _| {
        egui::CentralPanel::default().frame(Frame::NONE.fill(ink::RACK)).show(ctx, |ui| {
            let f = Face::fit_size(ui.max_rect().shrink(8.0), W, LEN);
            f.panel(ui.painter(), "M406B");
            draw(ui, &f, setter, &params, &tel);
        });
        ctx.request_repaint_after(std::time::Duration::from_millis(33));
    })
}

fn even<const N: usize>(l: &'static [&'static str; N]) -> [(f32, &'static str); N] {
    std::array::from_fn(|i| (i as f32 / (N - 1) as f32, l[i]))
}

/// THRESHOLD as the panel prints it: + 8 … 0 … − 12 (dBm)
pub const THRESHOLD: [&str; 11] = ["+8", "6", "4", "2", "0", "2", "4", "6", "8", "10", "−12"];
pub const SLOPE: [&str; 5] = ["2", "3", "5", "10", "L"];
pub const RECOVERY: [&str; 5] = ["1", "2", "3", "4", "5"];
pub const DE_ESS: [&str; 5] = ["0", "2", "4", "6", "8"];

fn draw(ui: &mut egui::Ui, f: &Face, s: &ParamSetter, p: &Params406B, t: &Telemetry) {
    let at = |a: f32, d: f32| f.at(a, d);
    let text = |ui: &egui::Ui, a: f32, d: f32, txt: &str, size: f32| {
        let (x, y) = at(a, d);
        f.text(ui.painter(), x, y, txt, size, ink::LABEL)
    };

    text(ui, 88.0, 50.0, "THRESHOLD", 11.0);
    let (x, y) = at(88.0, 118.0);
    f.knob(ui, s, &p.threshold, x, y, Size::Large, Cap::Black, &even(&THRESHOLD), 11);

    text(ui, 88.0, 210.0, "COMPRESSION", 11.0);
    let (x, y) = at(88.0, 272.0);
    f.dial(ui, s, &p.slope, x, y, Size::Large, Cap::Black, &even(&SLOPE), 5, Dial { wing: true, ..Dial::default() });
    f.push(ui, s, &p.meter_vu, x, y, Size::Small, Button::White);
    text(ui, 88.0, 322.0, if p.meter_vu.value() { "VU" } else { "GR" }, 9.0);

    // the split dial: RECOVERY over the top half, DE-ESS round the bottom half, one radius, clockwise each
    text(ui, 88.0, 356.0, "RECOVERY", 11.0);
    let (x, y) = at(88.0, 422.0);
    let split = Dial { legend_r: Some(46.0), ..Dial::default() };
    f.dial(ui, s, &p.recovery, x, y, Size::Large, Cap::Black, &even(&RECOVERY), 5, Dial { arc: (-66.0, 66.0), wing: true, ..split });
    f.dial(ui, s, &p.de_ess, x, y, Size::Large, Cap::Black, &even(&DE_ESS), 5, Dial { arc: (114.0, 246.0), on_ring: true, ..split });
    text(ui, 88.0, 482.0, "DE-ESS", 9.0);

    // the external GR / VU meter's reading, small under the keys
    let g = Telemetry::get;
    let txt = if p.meter_vu.value() { format!("VU {:+.1}", g(&t.out_db) + 20.0) } else { format!("GR {:.1} dB", g(&t.gr)) };
    text(ui, 88.0, 505.0, &txt, 8.5);

    let (x, y) = at(54.0, 545.0);
    f.led(ui.painter(), x, y, Led::Red, t.lamp.load(Ordering::Relaxed) && p.insert.value());
    let (x, y) = at(122.0, 545.0);
    f.push(ui, s, &p.insert, x, y, Size::Large, Button::White);
    text(ui, 88.0, 590.0, "COMPRESSOR / LIMITER", 8.0);
}

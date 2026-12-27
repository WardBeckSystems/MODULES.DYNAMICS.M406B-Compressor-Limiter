// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! Ward-Beck M406B Compressor/Limiter (1968|1).
//!
//! `dsp` is the signal path on its own (used by the Ward-Beck Audio Tap and, as WebAssembly, the XTM's
//! COMPRESSOR rack). With the default feature `vst` this crate is also a full VST3 / CLAP plugin whose editor is
//! the M406B front panel.

pub mod dsp;

#[cfg(feature = "vst")]
mod editor;
#[cfg(feature = "vst")]
pub use plugin::*;

#[cfg(feature = "vst")]
mod plugin {
    use crate::dsp::{Settings, DE_ESS_DB, M406B, RECOVERY_S, SLOPES, THRESHOLD_DBM};
    use nih_plug::prelude::*;
    use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
    use std::sync::Arc;

    /// Meter readings handed from the audio thread to the panel.
    #[derive(Default)]
    pub struct Telemetry {
        pub gr: AtomicU32,
        pub out_db: AtomicU32,
        pub lamp: AtomicBool,
    }

    impl Telemetry {
        pub fn get(a: &AtomicU32) -> f32 {
            f32::from_bits(a.load(Ordering::Relaxed))
        }
    }

    fn switch(name: &str, v: usize, max: i32, say: Arc<dyn Fn(i32) -> String + Send + Sync>) -> IntParam {
        IntParam::new(name, v as i32, IntRange::Linear { min: 0, max }).with_value_to_string(say)
    }

    #[derive(Params)]
    pub struct Params406B {
        #[persist = "editor-state"]
        pub editor_state: Arc<wbs_panel::nih_plug_egui::EguiState>,
        #[id = "ins"]
        pub insert: BoolParam,
        #[id = "thld"]
        pub threshold: IntParam,
        #[id = "slope"]
        pub slope: IntParam,
        #[id = "grvu"]
        pub meter_vu: BoolParam,
        #[id = "rec"]
        pub recovery: IntParam,
        #[id = "dess"]
        pub de_ess: IntParam,
    }

    impl Default for Params406B {
        fn default() -> Self {
            let d = Settings::default();
            Params406B {
                editor_state: crate::editor::default_state(),
                insert: BoolParam::new("INSERT", d.insert),
                threshold: switch("THRESHOLD", d.threshold, 10, Arc::new(|i| format!("{:+} dBm", THRESHOLD_DBM[i.clamp(0, 10) as usize]))),
                slope: switch("COMPRESSION", d.slope, 4, Arc::new(|i| if i >= 4 { "L".into() } else { format!("{}:1", SLOPES[i.max(0) as usize]) })),
                meter_vu: BoolParam::new("VU / GR", d.meter_vu).with_value_to_string(Arc::new(|v| if v { "VU".into() } else { "GR".into() })),
                recovery: switch("RECOVERY", d.recovery, 4, Arc::new(|i| format!("{} s", RECOVERY_S[i.clamp(0, 4) as usize]))),
                de_ess: switch("DE-ESS", d.de_ess, 4, Arc::new(|i| format!("{} dB", DE_ESS_DB[i.clamp(0, 4) as usize]))),
            }
        }
    }

    impl Params406B {
        pub fn settings(&self) -> Settings {
            Settings {
                insert: self.insert.value(),
                threshold: self.threshold.value() as usize,
                slope: self.slope.value() as usize,
                meter_vu: self.meter_vu.value(),
                recovery: self.recovery.value() as usize,
                de_ess: self.de_ess.value() as usize,
            }
        }

        /// The same settings from plain parameter values looked up by parameter id (bool 0 / 1, int as its index):
        /// how a host outside nih-plug (the Pro Tools build) drives the DSP.
        pub fn settings_from(v: &dyn Fn(&str) -> f32) -> Settings {
            let i = |id: &str| v(id).round().max(0.0) as usize;
            Settings { insert: v("ins") > 0.5, threshold: i("thld"), slope: i("slope"), meter_vu: v("grvu") > 0.5, recovery: i("rec"), de_ess: i("dess") }
        }
    }

    pub struct Plugin {
        params: Arc<Params406B>,
        dsp: M406B,
        telemetry: Arc<Telemetry>,
        /// The check-in with the Audio Tap on this computer (None until the host first initialises the plug-in).
        check_in: Option<wbs_panel::CheckIn>,
    }

    impl Default for Plugin {
        fn default() -> Self {
            Plugin { params: Arc::new(Params406B::default()), dsp: M406B::new(48000.0), telemetry: Arc::new(Telemetry::default()), check_in: None }
        }
    }

    impl nih_plug::prelude::Plugin for Plugin {
        const NAME: &'static str = "WBS M406B Compressor/Limiter";
        const VENDOR: &'static str = "Ward-Beck Systems";
        const URL: &'static str = "https://ward-beck.ca";
        const EMAIL: &'static str = "info@ward-beck.ca";
        const VERSION: &'static str = env!("CARGO_PKG_VERSION");
        const AUDIO_IO_LAYOUTS: &'static [AudioIOLayout] = &[
            AudioIOLayout { main_input_channels: NonZeroU32::new(2), main_output_channels: NonZeroU32::new(2), ..AudioIOLayout::const_default() },
            AudioIOLayout { main_input_channels: NonZeroU32::new(1), main_output_channels: NonZeroU32::new(1), ..AudioIOLayout::const_default() },
        ];
        type SysExMessage = ();
        type BackgroundTask = ();

        fn params(&self) -> Arc<dyn Params> {
            self.params.clone()
        }
        fn editor(&mut self, _e: AsyncExecutor<Self>) -> Option<Box<dyn Editor>> {
            crate::editor::create(self.params.clone(), self.telemetry.clone())
        }
        fn initialize(&mut self, _layout: &AudioIOLayout, configuration: &BufferConfig, context: &mut impl InitContext<Self>) -> bool {
            // once for each instance: a plug-in running in a DAW (Digital Audio Workstation) checks in with the local
            // Audio Tap, so that the Tap can list it (the posts run on their own thread, never the audio thread)
            if self.check_in.is_none() {
                self.check_in = Some(wbs_panel::CheckIn::start("M406B", "Compressor/Limiter", wbs_panel::format_of(context.plugin_api()), Self::VERSION));
            }
            self.dsp.set_sample_rate(configuration.sample_rate);
            true
        }
        fn reset(&mut self) {
            self.dsp.reset();
        }
        fn process(&mut self, buffer: &mut Buffer, _a: &mut AuxiliaryBuffers, _c: &mut impl ProcessContext<Self>) -> ProcessStatus {
            self.dsp.set(self.params.settings());
            self.dsp.process(buffer.as_slice());
            let m = self.dsp.meters;
            self.telemetry.gr.store(m.gr_db.to_bits(), Ordering::Relaxed);
            self.telemetry.out_db.store(m.out_dbfs.to_bits(), Ordering::Relaxed);
            self.telemetry.lamp.store(m.lamp, Ordering::Relaxed);
            ProcessStatus::Normal
        }
    }

    impl ClapPlugin for Plugin {
        const CLAP_ID: &'static str = "ca.ward-beck.m406b";
        const CLAP_DESCRIPTION: Option<&'static str> =
            Some("Ward-Beck M406B Compressor/Limiter (1969): threshold −12 … +8 dBm, 2/3/5/10:1 and limit, recovery ¼ … 5 s, de-ess");
        const CLAP_MANUAL_URL: Option<&'static str> = Some("https://wardbecksystems.github.io/MODULES.DYNAMICS.M406B-Compressor-Limiter/");
        const CLAP_SUPPORT_URL: Option<&'static str> = None;
        const CLAP_FEATURES: &'static [ClapFeature] = &[ClapFeature::AudioEffect, ClapFeature::Stereo, ClapFeature::Mono, ClapFeature::Compressor, ClapFeature::Limiter];
    }

    impl Vst3Plugin for Plugin {
        const VST3_CLASS_ID: [u8; 16] = *b"WBS-M406B-CmpLm1";
        const VST3_SUBCATEGORIES: &'static [Vst3SubCategory] = &[Vst3SubCategory::Fx, Vst3SubCategory::Dynamics];
    }

    #[cfg(test)]
    mod settings_from_tests {
        use super::*;

        #[test]
        fn settings_from_matches_settings() {
            let p = Params406B::default();
            let map = p.param_map();
            let v = |id: &str| {
                let (_, ptr, _) = map.iter().find(|(i, _, _)| i == id).expect(id);
                unsafe { ptr.unmodulated_plain_value() }
            };
            assert_eq!(Params406B::settings_from(&v), p.settings());
        }
    }

    nih_export_clap!(Plugin);
    nih_export_vst3!(Plugin);
}

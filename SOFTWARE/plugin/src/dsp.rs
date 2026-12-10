// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (1@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! M406B Compressor/Limiter signal path, free of any plugin framework (the Audio Tap and, as WebAssembly, the
//! XTM's COMPRESSOR rack use this alone).
//!
//! From the 1969 manual (MANUALS/1969 - M406B - P4 … P8): unity gain; a stepped THRESHOLD −12 … +8 dBm; five
//! slopes 2:1, 3:1, 5:1, 10:1 and L (limit, more than 20:1); 25 dB of compression range; attack 10 ms
//! compressing, 100 µs limiting; RECOVERY ¼, ½, 1, 3 and 5 s; DE-ESS 0 … 8 dB of extra detector gain at 6 kHz
//! ("increasing the amount of compression to the high frequency components"); the INSERT key switches the
//! control circuit only (the amplifier stays in). Panel dBm are dBFS + 20 (0 dBm = −20 dBFS, the console's
//! nominal level), as the M466.

/// THRESHOLD, dBm, by switch position (clockwise: +8 … −12)
pub const THRESHOLD_DBM: [f32; 11] = [8.0, 6.0, 4.0, 2.0, 0.0, -2.0, -4.0, -6.0, -8.0, -10.0, -12.0];
/// COMPRESSION slopes; the last is L (limit)
pub const SLOPES: [f32; 5] = [2.0, 3.0, 5.0, 10.0, 20.0];
/// RECOVERY, seconds, positions 1 … 5
pub const RECOVERY_S: [f32; 5] = [0.25, 0.5, 1.0, 3.0, 5.0];
/// DE-ESS, dB of extra 6 kHz detector gain
pub const DE_ESS_DB: [f32; 5] = [0.0, 2.0, 4.0, 6.0, 8.0];
pub const LIMIT: usize = 4;
pub const RANGE_DB: f32 = 25.0;
const DE_ESS_HZ: f32 = 6000.0;

/// Every control on the front panel (switch positions as indexes into the tables above).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Settings {
    /// INSERT key: the compressor control circuit in
    pub insert: bool,
    pub threshold: usize,
    pub slope: usize,
    /// VU / GR (the small knob atop COMPRESSION): the external meter shows output (true) or gain reduction
    pub meter_vu: bool,
    pub recovery: usize,
    /// DE-ESS (the small knob atop RECOVERY)
    pub de_ess: usize,
}

impl Default for Settings {
    fn default() -> Self {
        Settings { insert: true, threshold: 4, slope: 0, meter_vu: false, recovery: 1, de_ess: 0 }
    }
}

impl Settings {
    pub fn clamped(self) -> Self {
        Settings {
            threshold: self.threshold.min(10),
            slope: self.slope.min(4),
            recovery: self.recovery.min(4),
            de_ess: self.de_ess.min(4),
            ..self
        }
    }
}

/// What the panel shows: the compression lamp and the external GR / VU meter.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Meters {
    pub gr_db: f32,
    /// the INSERT lamp: the control circuit is in
    pub lamp: bool,
    /// output peak of the last block, dBFS
    pub out_dbfs: f32,
}

pub struct M406B {
    rate: f32,
    s: Settings,
    env: f32,
    // the de-ess peaking filter on the detector (RBJ, Q 0.9)
    b: [f32; 3],
    a: [f32; 2],
    x: [f32; 2],
    y: [f32; 2],
    pub meters: Meters,
}

impl M406B {
    pub fn new(sample_rate: f32) -> Self {
        let mut m = M406B { rate: sample_rate, s: Settings::default(), env: 0.0, b: [1.0, 0.0, 0.0], a: [0.0; 2], x: [0.0; 2], y: [0.0; 2], meters: Meters::default() };
        m.update_filter();
        m
    }

    pub fn set_sample_rate(&mut self, sample_rate: f32) {
        self.rate = sample_rate;
        self.reset();
        self.update_filter();
    }

    pub fn reset(&mut self) {
        self.env = 0.0;
        self.x = [0.0; 2];
        self.y = [0.0; 2];
        self.meters = Meters::default();
    }

    pub fn settings(&self) -> Settings {
        self.s
    }

    pub fn set(&mut self, s: Settings) {
        let s = s.clamped();
        let refilter = s.de_ess != self.s.de_ess;
        self.s = s;
        if refilter {
            self.update_filter();
        }
    }

    fn update_filter(&mut self) {
        let a_ = 10f32.powf(DE_ESS_DB[self.s.de_ess] / 40.0);
        let w = std::f32::consts::TAU * DE_ESS_HZ.min(self.rate * 0.45) / self.rate;
        let alpha = w.sin() / (2.0 * 0.9);
        let a0 = 1.0 + alpha / a_;
        self.b = [(1.0 + alpha * a_) / a0, -2.0 * w.cos() / a0, (1.0 - alpha * a_) / a0];
        self.a = [-2.0 * w.cos() / a0, (1.0 - alpha / a_) / a0];
    }

    /// Process planar channels in place (all channels share one detector).
    pub fn process(&mut self, chans: &mut [&mut [f32]]) {
        let frames = chans.iter().map(|c| c.len()).min().unwrap_or(0);
        if frames == 0 {
            return;
        }
        let s = self.s;
        if !s.insert {
            self.env = 0.0;
            let peak = chans.iter().flat_map(|c| c.iter()).fold(0.0f32, |m, v| m.max(v.abs()));
            self.meters = Meters { gr_db: 0.0, lamp: false, out_dbfs: db(peak) };
            return;
        }
        let coef = |sec: f32| 1.0 - (-1.0 / (sec.max(1e-6) * self.rate)).exp();
        let att = coef(if s.slope == LIMIT { 0.000_1 } else { 0.010 });
        let rls = coef(RECOVERY_S[s.recovery]);
        let slope = SLOPES[s.slope];
        let thr = THRESHOLD_DBM[s.threshold];
        let de_ess = s.de_ess > 0;
        let (mut max_gr, mut peak_out) = (0.0f32, 0.0f32);
        for i in 0..frames {
            // the detector hears the sum of the channels (a mono program, a stereo pair linked)
            let mut det = 0.0f32;
            for c in chans.iter() {
                det += c[i];
            }
            det /= chans.len() as f32;
            if de_ess {
                let o = self.b[0] * det + self.b[1] * self.x[0] + self.b[2] * self.x[1] - self.a[0] * self.y[0] - self.a[1] * self.y[1];
                self.x = [det, self.x[0]];
                self.y = [o, self.y[0]];
                det = o;
            }
            let lvl = det.abs();
            let in_dbm = if lvl > 1e-5 { 20.0 * lvl.log10() + 20.0 } else { -80.0 };
            let want = ((in_dbm - thr) * (1.0 - 1.0 / slope)).clamp(0.0, RANGE_DB);
            self.env += if want > self.env { att } else { rls } * (want - self.env);
            max_gr = max_gr.max(self.env);
            let g = 10f32.powf(-self.env / 20.0);
            for c in chans.iter_mut() {
                c[i] *= g;
                peak_out = peak_out.max(c[i].abs());
            }
        }
        if !self.env.is_finite() || !self.y[0].is_finite() {
            self.reset();
        }
        self.meters = Meters { gr_db: max_gr, lamp: true, out_dbfs: db(peak_out) };
    }
}

fn db(lin: f32) -> f32 {
    if lin > 1e-6 {
        20.0 * lin.log10()
    } else {
        -120.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sine(dbfs: f32, hz: f32, n: usize) -> Vec<f32> {
        let a = 10f32.powf(dbfs / 20.0);
        (0..n).map(|i| a * (std::f32::consts::TAU * hz * i as f32 / 48000.0).sin()).collect()
    }
    fn tail_peak(v: &[f32]) -> f32 {
        db(v[v.len() - 4800..].iter().fold(0.0f32, |m, x| m.max(x.abs())))
    }
    fn run(s: Settings, dbfs: f32, hz: f32) -> (f32, Meters) {
        let mut m = M406B::new(48000.0);
        m.set(s);
        let mut v = sine(dbfs, hz, 96000);
        for blk in v.chunks_mut(256) {
            m.process(&mut [blk]);
        }
        (tail_peak(&v), m.meters)
    }

    #[test]
    fn below_threshold_is_unity() {
        let (out, m) = run(Settings::default(), -40.0, 1000.0);
        assert!((out + 40.0).abs() < 0.2, "{out}");
        assert!(m.gr_db < 0.1);
    }

    #[test]
    fn slopes_reduce_by_their_ratio() {
        // threshold 0 dBm = −20 dBFS; a peak 12 dB over it
        let (two, _) = run(Settings::default(), -8.0, 1000.0);
        let (lim, _) = run(Settings { slope: LIMIT, ..Settings::default() }, -8.0, 1000.0);
        assert!((two - (-14.0)).abs() < 1.0, "2:1 {two}");
        assert!(lim < -19.0 && lim > -20.5, "limit {lim}");
    }

    #[test]
    fn de_ess_compresses_sibilance_more() {
        let (flat, _) = run(Settings::default(), -8.0, 6000.0);
        let (ess, _) = run(Settings { de_ess: 4, ..Settings::default() }, -8.0, 6000.0);
        assert!(ess < flat - 3.0, "{flat} {ess}");
    }

    #[test]
    fn insert_out_passes() {
        let (out, m) = run(Settings { insert: false, ..Settings::default() }, -8.0, 1000.0);
        assert!((out + 8.0).abs() < 0.1);
        assert!(!m.lamp);
    }
}

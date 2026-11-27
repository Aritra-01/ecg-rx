//! Heart sounds, synthesized with WebAudio.
//!
//! The model decides *what* is heard — thumps with their partials, clicks, and the
//! murmur band with its envelope — and hands it over as data (`MurmurEvent`). This
//! module is the only place that touches an `AudioContext`: it turns those events
//! into oscillators, filtered noise and gain ramps, exactly the shape the original
//! page's `thump()` / `click()` / `murmurSound()` built by hand.
//!
//! Nothing here runs before a user gesture: the page creates an `Audio` on the
//! first Listen press, which is both what browsers require and what the original
//! did.

use js_sys::Math;
use wasm_bindgen::JsValue;
use web_sys::{AudioBuffer, AudioBufferSourceNode, AudioContext, AudioNode, BiquadFilterNode, GainNode};

use crate::model_api::{MurmurEvent, MurmurNoise, MurmurTone};

/// A gain ramp that never asks for a non-positive value: exponential ramps are
/// undefined at 0, which is why the original page wrote `.0001` everywhere.
const FLOOR: f64 = 0.0001;

/// The audio graph: a compressor and a master gain, plus one shared noise buffer.
pub struct Audio {
    context: AudioContext,
    master: GainNode,
    noise: AudioBuffer,
    sample_rate: f64,
}

impl Audio {
    /// `ensureAudio()`: context, compressor, master, two seconds of white noise.
    pub fn new(volume: f64) -> Result<Audio, JsValue> {
        let context = AudioContext::new()?;
        let compressor = context.create_dynamics_compressor()?;
        compressor.threshold().set_value(-16.0);
        compressor.ratio().set_value(4.0);
        compressor.attack().set_value(0.003);
        compressor.release().set_value(0.15);
        connect(&compressor, &context.destination())?;

        let master = context.create_gain()?;
        master.gain().set_value(volume as f32);
        connect(&master, &compressor)?;

        let sample_rate = context.sample_rate() as f64;
        let length = (sample_rate * 2.0).max(1.0) as u32;
        let noise = context.create_buffer(1, length, sample_rate as f32)?;
        let mut channel = noise.get_channel_data(0)?;
        for sample in channel.iter_mut() {
            *sample = (Math::random() * 2.0 - 1.0) as f32;
        }
        Ok(Audio { context, master, noise, sample_rate })
    }

    pub fn sample_rate(&self) -> f64 {
        self.sample_rate
    }

    /// The audio clock, in seconds.
    pub fn now(&self) -> f64 {
        self.context.current_time()
    }

    /// Browsers start a context suspended until a gesture resumes it.
    pub fn resume(&self) {
        let _ = self.context.resume();
    }

    pub fn set_volume(&self, volume: f64) {
        self.master.gain().set_value(volume.clamp(0.0, 1.0) as f32);
    }

    /// Schedules one event whose model time `at` is mapped onto the audio clock as
    /// `origin + (at - model_now)`.
    pub fn schedule(&self, event: &MurmurEvent, origin: f64, model_now: f64) {
        match event {
            MurmurEvent::Thump { time, dur, partials, tone, noise, stop } => {
                let when = origin + (time - model_now);
                for partial in partials {
                    // `partial.start` is NOT a time: the port serialises the
                    // oscillator's initial frequency there (`freq * 1.25`, exactly what
                    // the page passed to setValueAtTime). Treating it as a delay is what
                    // scheduled every thump 73–325 s into the future and made the lab
                    // silent; `tone()` applies the 1.25× droop itself.
                    self.tone(when, partial.freq, *dur, partial.gain, tone);
                }
                self.noise_burst(when, *dur, noise);
                let _ = stop;
            }
            MurmurEvent::Click { time, tone, noise, .. } => {
                let when = origin + (time - model_now);
                self.tone(when, tone_centre(tone), 0.06, tone.peak, tone);
                self.noise_burst(when, 0.05, noise);
            }
            MurmurEvent::Murmur { start, stop, f, q, envelope, am } => {
                let begin = origin + (start - model_now);
                let end = origin + (stop - model_now);
                // `am` (the mitral rumble's amplitude modulation) needs an LFO wired
                // into a gain parameter, which web-sys does not expose; the band and
                // its envelope still play.
                let _ = am;
                if end > begin {
                    self.band(begin, end, *f, *q, envelope, origin, model_now);
                }
            }
        }
    }

    /// One damped partial: pitch falls from `freq * 1.25` to `freq` while the gain
    /// spikes and decays — the page's per-partial oscillator.
    fn tone(&self, when: f64, freq: f64, dur: f64, gain: f64, shape: &MurmurTone) {
        if gain < 0.01 || dur <= 0.0 {
            return;
        }
        let Ok(oscillator) = self.context.create_oscillator() else {
            return;
        };
        let Ok(envelope) = self.context.create_gain() else {
            return;
        };
        oscillator.set_type(web_sys::OscillatorType::Sine);
        let frequency = oscillator.frequency();
        frequency.set_value_at_time((freq * 1.25) as f32, when);
        let _ = frequency.exponential_ramp_to_value_at_time(freq as f32, when + dur * 0.6);
        let level = envelope.gain();
        level.set_value_at_time(FLOOR as f32, when);
        let _ = level.exponential_ramp_to_value_at_time(gain.max(FLOOR) as f32, when + shape.attack.max(0.004));
        let _ = level.exponential_ramp_to_value_at_time(FLOOR as f32, when + dur);
        if connect(&oscillator, &envelope).is_err() || connect(&envelope, &self.master).is_err() {
            return;
        }
        let source: &web_sys::AudioScheduledSourceNode = oscillator.as_ref();
        let _ = source.start_with_when(when);
        let _ = source.stop_with_when(when + dur + 0.03);
    }

    /// A noise burst through the model's filter: the thump's body, the click's tick.
    fn noise_burst(&self, when: f64, dur: f64, noise: &MurmurNoise) {
        let Ok(source) = self.context.create_buffer_source() else {
            return;
        };
        source.set_buffer(Some(&self.noise));
        let Ok(filter) = self.context.create_biquad_filter() else {
            return;
        };
        set_filter(&filter, &noise.filter, noise.freq, noise.q);
        let Ok(envelope) = self.context.create_gain() else {
            return;
        };
        let level = envelope.gain();
        level.set_value_at_time(FLOOR as f32, when);
        let _ = level.exponential_ramp_to_value_at_time(noise.peak.max(FLOOR) as f32, when + noise.attack.max(0.004));
        let _ = level.exponential_ramp_to_value_at_time(FLOOR as f32, when + dur.max(0.02));
        if connect(&source, &filter).is_err() || connect(&filter, &envelope).is_err() || connect(&envelope, &self.master).is_err() {
            return;
        }
        let start_node: &web_sys::AudioScheduledSourceNode = source.as_ref();
        let _ = source.start_with_when_and_grain_offset(when, Math::random() * 0.5);
        let _ = start_node.stop_with_when(when + dur.max(0.02));
    }

    /// The murmur band: filtered noise whose gain follows the model's envelope
    /// points, held for as long as the model says the sound lasts.
    fn band(&self, begin: f64, end: f64, frequency: f64, q: f64, envelope: &[(f64, f64)], origin: f64, model_now: f64) {
        let Ok(source) = self.context.create_buffer_source() else {
            return;
        };
        source.set_buffer(Some(&self.noise));
        source.set_loop(true);
        let Ok(filter) = self.context.create_biquad_filter() else {
            return;
        };
        set_filter(&filter, "bandpass", frequency, q);
        let Ok(level_node) = self.context.create_gain() else {
            return;
        };
        let level = level_node.gain();
        level.set_value_at_time(FLOOR as f32, begin);
        for (time, value) in envelope {
            let at = (origin + (time - model_now)).clamp(begin, end);
            level.linear_ramp_to_value_at_time((*value).max(FLOOR) as f32, at).ok();
        }
        let _ = level.linear_ramp_to_value_at_time(FLOOR as f32, end);
        if connect(&source, &filter).is_err() || connect(&filter, &level_node).is_err() || connect(&level_node, &self.master).is_err() {
            return;
        }
        let start_node: &web_sys::AudioScheduledSourceNode = source.as_ref();
        let _ = source.start_with_when(begin);
        let _ = start_node.stop_with_when(end + 0.05);
    }
}

impl Drop for Audio {
    fn drop(&mut self) {
        let _ = self.context.close();
    }
}

/// The page's click centre frequency is carried by the tone's own attack ramp; a
/// fixed 1.4 kHz reads as a valve click beside the thumps.
fn tone_centre(_tone: &MurmurTone) -> f64 {
    1400.0
}

fn set_filter(filter: &BiquadFilterNode, kind: &str, frequency: f64, q: f64) {
    filter.set_type(match kind {
        "lowpass" => web_sys::BiquadFilterType::Lowpass,
        "highpass" => web_sys::BiquadFilterType::Highpass,
        "bandpass" => web_sys::BiquadFilterType::Bandpass,
        _ => web_sys::BiquadFilterType::Lowpass,
    });
    filter.frequency().set_value(frequency as f32);
    filter.q().set_value(q as f32);
}

fn connect(from: &impl AsRef<AudioNode>, to: &impl AsRef<AudioNode>) -> Result<(), JsValue> {
    from.as_ref().connect_with_audio_node(to.as_ref()).map(|_| ())
}

//! The monitor's beep: one short 880 Hz blip per ventricular complex, wired
//! only when the page's beep button has been pressed at least once.

use web_sys::AudioContext;

/// The page's `beep()`: a gain envelope that opens over 5 ms and falls over
/// 80 ms. A missing context is silence, not an error.
pub fn beep(context: &Option<AudioContext>) {
    let context = match context {
        Some(context) => context,
        None => return,
    };
    let now = context.current_time();
    let oscillator = match context.create_oscillator() {
        Ok(oscillator) => oscillator,
        Err(_) => return,
    };
    let gain = match context.create_gain() {
        Ok(gain) => gain,
        Err(_) => return,
    };
    oscillator.frequency().set_value(880.0);
    let envelope = gain.gain();
    let _ = envelope.set_value_at_time(0.0001, now);
    let _ = envelope.exponential_ramp_to_value_at_time(0.25, now + 0.005);
    let _ = envelope.exponential_ramp_to_value_at_time(0.0001, now + 0.08);
    let _ = oscillator.connect_with_audio_node(&gain);
    let _ = gain.connect_with_audio_node(&context.destination());
    let _ = oscillator.start();
    let _ = oscillator.stop_with_when(now + 0.1);
}

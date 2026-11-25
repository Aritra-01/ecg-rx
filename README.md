<div align="center">

# ECG RX

**Two interactive cardiology labs in a single HTML file.**

A live 12‑lead ECG simulator and a heart murmur phonocardiogram — no build step, no dependencies, no server.

[![Live demo](https://img.shields.io/badge/%E2%96%B6_live_demo-open-0b6b3a?style=for-the-badge)](https://aritra-01.github.io/ecg-rx/)
[![HTML](https://img.shields.io/badge/HTML-single_file-E34F26?style=flat-square&logo=html5&logoColor=white)](index.html)
[![Dependencies](https://img.shields.io/badge/dependencies-0-2ea44f?style=flat-square)](.)
[![Build](https://img.shields.io/badge/build_step-none-2ea44f?style=flat-square)](.)
[![License](https://img.shields.io/badge/license-MIT-1f6feb?style=flat-square)](LICENSE)

<img src="assets/ecg-lab.png" alt="ECG Lab — condition picker, live monitor, beat anatomy, 12-lead ECG and conduction system" width="100%">

</div>

---

## What this is

Two teaching labs that run entirely in the browser. Each one is a self-contained page: open it, pick a condition from the top, and watch every panel respond in real time from the same underlying simulation.

<table>
<tr>
<td width="50%" valign="top">

### 🫀 ECG Lab

Pick one of **26 cardiac conditions** and the monitor, the conduction diagram and the full 12‑lead ECG all change together, beat by beat.

- Scrolling monitor at 25 mm/s, 10 mm/mV
- All 12 leads selectable
- Enlarged beat with labelled P, QRS, ST, T and U waves
- PR / QRS / QT brackets drawn on the waveform
- Conduction system lighting up as the impulse travels
- Optional QRS beep

<img src="assets/ecg-lab-dark.png" alt="ECG Lab in dark mode" width="100%">

</td>
<td width="50%" valign="top">

### 🫁 Heart Murmur Lab

Pick a murmur, press **Listen**, and hear it while the heart, the blood flow and the sound trace move in time.

- **21 conditions** grouped by mechanism
- Real synthesised audio via the Web Audio API
- Animated valves, chambers and abnormal jets
- Phonocardiogram drawn from the same signal you hear
- Manoeuvres that change the sound (Valsalva, inspiration, squatting)
- Chest map showing where to listen and where it radiates

<img src="assets/heart-murmur-lab-dark.png" alt="Heart Murmur Lab in dark mode" width="100%">

</td>
</tr>
</table>

## Quick start

```bash
git clone https://github.com/Aritra-01/ecg-rx.git
cd ecg-rx
```

Then either double-click `index.html`, or serve it:

```bash
python -m http.server 8000
# open http://localhost:8000
```

That's it. There is nothing to install, compile or configure.

## Controls

| Where | Control | What it does |
| --- | --- | --- |
| ECG Lab | Condition chips | Load a rhythm; every panel updates |
| ECG Lab | Lead buttons | Switch which lead feeds the monitor |
| ECG Lab | Pause / 0.5× / 1× | Freeze the trace or slow the sweep |
| ECG Lab | Beep | Click on every QRS |
| Murmur Lab | **Listen** | Start/stop the audio engine |
| Murmur Lab | Heart rate | 45–130 bpm, live |
| Murmur Lab | Murmur level | Blend the abnormal flow against the normal heart sounds |
| Murmur Lab | Maneuver buttons | Apply a bedside manoeuvre and hear the difference |

Audio needs one click on **Listen** before the browser will play anything — that's the standard autoplay rule, not a bug.

## How it works

The interesting part is that nothing here is a recorded sample. Every waveform, every sound and every animation is generated from a description of the condition.

**The ECG engine.** Each lead is stored as amplitudes for P, Q, R, S and T. A beat is rendered by summing Gaussian bumps at the right fractions of the QRS duration, with the T wave placed by the QT interval and ST elevation drawn as a plateau between them. Conditions don't replace the renderer — they *modify* the parameters: atrial fibrillation writes a fibrillatory baseline instead of P waves, hyperkalaemia multiplies and narrows every T wave, LVH scales the voltages and adds a strain pattern.

**One clock for three panels.** The rhythm generator produces a single timeline of atrial and ventricular events per condition. The monitor, the beat-anatomy view and the conduction diagram all read from that same timeline, which is why a dropped beat in Wenckebach shows up as a missing pulse in all three at once.

**The audio.** The murmur lab synthesises the heart sounds with oscillators and filtered noise, shaped by the selected lesion and the current cardiac phase, then draws the phonocardiogram from the same signal definition — so what you see is what you hear.

**Rendering.** Plain Canvas 2D for the traces, inline SVG for the anatomy, requestAnimationFrame for the loop. Device pixel ratio is handled explicitly so the traces stay sharp on retina displays.

## Project structure

```
ecg-rx/
├── index.html               # ECG Lab     — markup, styles, simulation
├── heart-murmur-lab.html    # Murmur Lab  — markup, styles, audio
├── favicon.svg
├── assets/                  # preview images used by this README
└── LICENSE
```

## Browser support

Current Chrome, Edge, Firefox and Safari, desktop and mobile. Requires Canvas 2D, SVG and the Web Audio API (murmur lab only). Fonts load from Google Fonts; offline you get a system-font fallback and everything still works.

Both pages follow your OS light/dark setting and re-layout down to a 390 px phone viewport.

## License

[MIT](LICENSE) — use it, fork it, teach with it, ship it.

---

<div align="center">
<sub>Educational simulation. Patterns are typical teaching examples, not patient data — always interpret real findings alongside the clinical picture.</sub>
</div>

<div align="center">

# ECG RX

**Two interactive cardiology labs in a single HTML file.**

A live 12‑lead ECG simulator and a heart murmur phonocardiogram — no build step, no dependencies, no server.

[![Open the live demo](https://img.shields.io/badge/%E2%96%B6_open_live_demo-0b6b3a?style=for-the-badge&logoColor=white)](https://aritra-01.github.io/ecg-rx/)
[![License](https://img.shields.io/badge/license-MIT-1f6feb?style=flat-square)](LICENSE)
[![No dependencies](https://img.shields.io/badge/dependencies-0-2ea44f?style=flat-square)](.)
[![No build](https://img.shields.io/badge/build_step-none-2ea44f?style=flat-square)](.)
[![Vanilla JS](https://img.shields.io/badge/vanilla-JS-f7df1e?style=flat-square&logo=javascript&logoColor=black)](.)
[![PRs welcome](https://img.shields.io/badge/PRs-welcome-ff69b4?style=flat-square)](.)

</div>

<img src="assets/demo-ecg.gif" alt="The ECG RX monitor scrolling through five rhythms: normal sinus, atrial fibrillation, atrial flutter, ventricular tachycardia and ventricular fibrillation" width="100%">

<div align="center"><sub>Rendered live from the app's own canvas — five rhythms, one shared heart model.</sub></div>

---

## Open it in 10 seconds

| | |
| --- | --- |
| 🫀 **ECG Lab** | **[aritra-01.github.io/ecg-rx](https://aritra-01.github.io/ecg-rx/)** |
| 🫁 **Heart Murmur Lab** | **[aritra-01.github.io/ecg-rx/heart-murmur-lab.html](https://aritra-01.github.io/ecg-rx/heart-murmur-lab.html)** |

Or take it offline in two commands:

```bash
git clone https://github.com/Aritra-01/ecg-rx.git
cd ecg-rx && python -m http.server 8000
```

No `npm install`. No `node_modules`. No bundler. Two HTML files that open on any laptop, tablet or phone.

---

## Why this exists

Rhythm interpretation is taught with still images, but an ECG is a *moving* signal. A flutter wave looks like a sawtooth on paper; the thing you have to recognise is a circuit spinning at 300 beats per minute while the AV node lets every second or third beat through.

So every waveform here is **generated, not sampled**. Change the condition and 26 rhythms, the conduction system, the beat anatomy and the full 12‑lead all rebuild from the same underlying heart model — in the same frame.

<table>
<tr>
<td width="50%" valign="top">

### 🫀 ECG Lab — 26 conditions

Six groups, from *normal sinus* to *torsades de pointes*.

- Scrolling monitor at **25 mm/s · 10 mm/mV**
- All **12 leads** selectable, each with its own morphology
- Enlarged beat with **P, QRS, ST, T, U** labelled
- **PR / QRS / QT** measured on the trace itself
- Conduction system that lights up **as the impulse travels**
- Optional QRS beep

<img src="assets/ecg-lab.png" alt="ECG Lab interface" width="100%">

</td>
<td width="50%" valign="top">

### 🫁 Heart Murmur Lab — 14 conditions

Valvular, congenital and structural, with **real audio**.

- **Listen** button synthesises the murmur live
- Animated valves, chambers and abnormal jets
- Phonocardiogram drawn from the **same signal you hear**
- **5 bedside manoeuvres** that change the sound
- Chest map: where to listen, where it radiates

<img src="assets/heart-murmur-lab.png" alt="Heart Murmur Lab interface" width="100%">

</td>
</tr>
</table>

<details>
<summary><b>Same two labs, dark mode</b> — they follow your OS automatically</summary>
<br>
<table>
<tr>
<td width="50%"><img src="assets/ecg-lab-dark.png" alt="ECG Lab in dark mode" width="100%"></td>
<td width="50%"><img src="assets/heart-murmur-lab-dark.png" alt="Heart Murmur Lab in dark mode" width="100%"></td>
</tr>
</table>
</details>

---

## The interesting bits

**Everything is simulated, nothing is recorded.**
Each lead is stored as five amplitudes — P, Q, R, S, T. A beat is that set summed as Gaussian bumps positioned by the QRS width, with the T wave placed by the QT interval and ST elevation drawn as a plateau between them. A condition never rewrites the renderer; it *modifies the parameters*. Atrial fibrillation writes a fibrillatory baseline where P waves should be. Hyperkalaemia narrows and multiplies every T wave. LVH scales voltage up and adds a strain pattern in the lateral leads.

**One clock drives three panels.**
The rhythm generator outputs a single timeline of atrial and ventricular events. The monitor, the beat anatomy and the conduction diagram all read from it — which is why a dropped beat in Wenckebach goes missing in all three of them at once, instead of only where you happen to be looking.

**The murmur you see is the murmur you hear.**
Heart sounds are built from oscillators and filtered noise, gated by the current cardiac phase and shaped by the lesion. The phonocardiogram is drawn from that same signal definition, so the trace can't drift from the audio.

**Plain Canvas 2D and inline SVG.**
No framework, no animation library, no charting package. Device pixel ratio is handled explicitly, so the traces stay sharp on retina displays and at any zoom.

<details>
<summary><b>Project structure</b></summary>

```
ecg-rx/
├── index.html               # ECG Lab     — markup, styles, simulation
├── heart-murmur-lab.html    # Murmur Lab  — markup, styles, audio
├── favicon.svg
├── assets/                  # README images
├── LICENSE
└── README.md
```
</details>

---

## Controls

<table>
<tr><th align="left">Action</th><th align="left">Mouse / touch</th><th align="left">Keyboard</th></tr>
<tr><td>Change condition</td><td>Condition chip</td><td><kbd>←</kbd> <kbd>→</kbd></td></tr>
<tr><td>Switch lead</td><td>Lead buttons</td><td><kbd>1</kbd>–<kbd>9</kbd></td></tr>
<tr><td>Pause / resume</td><td>Pause button</td><td><kbd>Space</kbd></td></tr>
<tr><td>Listen to a murmur</td><td>Listen button</td><td><kbd>Space</kbd></td></tr>
<tr><td>Autoplay the tour</td><td>Auto‑tour button</td><td>—</td></tr>
</table>

**Auto‑tour** cycles through every rhythm on a five‑second beat — handy for a lecture, a demo, or letting it run on a second monitor.

## Deep links

Every condition has a URL, so you can send exactly the strip you mean:

| Link | Opens |
| --- | --- |
| [`#af`](https://aritra-01.github.io/ecg-rx/#af) | Atrial fibrillation |
| [`#flutter`](https://aritra-01.github.io/ecg-rx/#flutter) | Atrial flutter |
| [`#vt`](https://aritra-01.github.io/ecg-rx/#vt) | Ventricular tachycardia |
| [`#chb`](https://aritra-01.github.io/ecg-rx/#chb) | Complete heart block |
| [`heart-murmur-lab.html#as`](https://aritra-01.github.io/ecg-rx/heart-murmur-lab.html#as) | Aortic stenosis |
| [`heart-murmur-lab.html#pda`](https://aritra-01.github.io/ecg-rx/heart-murmur-lab.html#pda) | Patent ductus arteriosus |

Editing the hash retargets the lab live — no reload.

---

## Built with

`Canvas 2D` · `inline SVG` · `Web Audio API` · `requestAnimationFrame` · zero dependencies

Both pages are responsive down to a 390 px phone, keyboard-operable, respect `prefers-reduced-motion`, and follow `prefers-color-scheme`.

## Contributing

Issues and pull requests are welcome — especially corrections from anyone who teaches this material. If a waveform doesn't look like the real thing, that's a bug, and I'd rather know.

## License

[MIT](LICENSE) — use it, fork it, teach with it.

<div align="center">
<br>
<sub>Waveforms and sounds are simulated to teach typical patterns. Real recordings vary between patients — always interpret alongside the clinical picture.</sub>
</div>

---

<div align="center">
<img src="https://api.star-history.com/svg?repos=Aritra-01/ecg-rx&type=Date" alt="Star history" width="640">
</div>

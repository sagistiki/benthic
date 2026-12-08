"""The promo's sound: no music, only the film's own sounds, each on its frame.

Every event comes from promo/remotion/src/final-cut.json (the same cut the picture is built from) and
from what happens inside each shot (where the kit film lands a word, flips a toggle, pops a blob).
All of it is synthesized here; nothing is sampled.

    python3 -m tymbal render promo/sound/sound.py --out promo/sound/out/sound

The character: close and soft (room, air), glassy on the glass, round little pops for the blobs,
a low warm thump on the big cuts. Nothing busy: the picture leads.
"""

import json
from pathlib import Path

import numpy as np
from tymbal.core import SR
from tymbal.session import Session

HERE = Path(__file__).resolve().parent
CUT = json.loads((HERE.parent / "remotion" / "src" / "final-cut.json").read_text())
FPS = 60.0
BAR = 100
BEAT = 25
TOTAL = sum(s["bars"] for s in CUT["shots"]) * BAR / FPS

# ----- where things happen (seconds) -----

starts = []
at = 0
for s in CUT["shots"]:
    starts.append((at, s))
    at += s["bars"] * BAR


def sec(frame):
    return frame / FPS


EV = {k: [] for k in ("thump", "whoosh", "tick", "ting", "pop", "key", "land", "riser", "swell", "shimmer", "sweep")}

for start, s in starts:
    kind, sound, n = s["kind"], s.get("sound"), s["bars"] * BAR
    t0 = sec(start)
    if kind == "opening":
        EV["swell"].append((sec(6), 1.3, 0.55))                 # the square draws itself
        EV["sweep"].append((sec(95), 1.5, 0.6, 300, 2400))       # and bends into a squircle
        EV["ting"].append((sec(180), 1568.0, 0.35))
    elif sound == "land":
        EV["thump"].append((sec(start + 5), 1.0))                # "Soft." lands on its beat
        EV["land"].append((sec(start + 5), 1.0))
        EV["whoosh"].append((sec(start + 30), 0.55, 0.9, 1.0, -0.2))   # the glass card slides in from the right
        for b in range(4, 8):                                    # its controls move on the beat
            EV["tick"].append((sec(start + 5 + b * BEAT), 2400 if b % 2 else 1900, 0.6))
    elif sound == "word":
        EV["thump"].append((t0, 0.8))
        EV["land"].append((t0, 0.7))
        for b in range(1, 4):                                    # a new page each beat
            EV["tick"].append((sec(start + b * BEAT), 2100 + 200 * b, 0.45))
    elif sound == "sweep":
        EV["thump"].append((t0, 0.9))
        EV["whoosh"].append((t0 + 0.05, 3.2, 0.7, -0.7, 0.7))    # the camera sweeps across the wall
        for k in range(1, 16):                                   # a card lights every half beat
            EV["tick"].append((sec(start + k * BEAT / 2), 2600 + 120 * (k % 4), 0.32))
    elif sound == "screen":
        EV["thump"].append((t0, 0.75))
        EV["whoosh"].append((t0, 0.6, 0.55, -0.3, 0.3))          # the camera settles on the screen
        EV["tick"].append((sec(start + 10), 1800, 0.5))          # the caption snaps in
    elif sound == "glass":
        EV["thump"].append((t0, 0.7))
        EV["ting"].append((t0 + 0.02, 1318.5, 0.9))              # glass
        EV["ting"].append((t0 + 0.42, 1975.5, 0.55))
        EV["sweep"].append((t0 + 0.2, 1.4, 0.45, 900, 5200))     # the lens slides over the word
    elif sound == "flip":
        EV["thump"].append((t0, 0.7))
        wipe = sec(start + 50)                                   # the wipe, beats 4 to 6 of the clip (from 50)
        EV["riser"].append((wipe - 0.85, 0.85, 0.9))
        EV["whoosh"].append((wipe, 0.9, 1.0, -0.8, 0.8))
        EV["land"].append((wipe + 0.83, 0.6))
        for b in (6, 7):                                         # the colour sets flip on the beat
            EV["ting"].append((sec(start + b * BEAT), [1760.0, 2093.0][b - 6], 0.45))
    elif sound == "blobs":
        EV["thump"].append((t0, 0.6))
        notes = [523.3, 659.3, 784.0, 880.0, 1046.5, 1318.5]
        for i, f in enumerate(notes):                            # each blob pops in, a note higher
            EV["pop"].append((t0 + (0.25 + i * 0.5) * 25 / FPS, f, 0.9))
    elif sound == "bento":
        EV["thump"].append((t0, 0.8))
        for k in range(1, 4):                                    # a new look every two beats
            EV["sweep"].append((sec(start + k * 2 * BEAT) - 0.12, 0.45, 0.35, 1200, 4800))
            EV["tick"].append((sec(start + k * 2 * BEAT), 2000, 0.4))
    elif sound == "code":
        EV["thump"].append((t0, 0.6))
        text = [("$ cargo add benthic", 0.0, 1.5), ("use benthic::widgets::*;", 2.0, 2.5),
                ('ui.add(Toggle::new(&mut on).label("Notifications"));', 3.0, 5.0),
                ('ui.add(Slider::new(&mut volume, 0.0..=1.0).label("Volume"));', 5.0, 8.0),
                ('ui.add(Button::new("Save").icon("check"));', 8.0, 10.0)]
        rng = np.random.default_rng(7)
        for line, a, b in text:                                  # one key a character, as it types
            if b <= a:
                EV["key"].append((t0 + a * BEAT / FPS, 0.5))
                continue
            for c in range(len(line)):
                if c % 2 == 0:                                   # every other character: a fast typist, not a hail
                    when = t0 + (a + (b - a) * c / len(line)) * BEAT / FPS + rng.uniform(-0.006, 0.006)
                    EV["key"].append((when, 0.35 + 0.25 * rng.random()))
        EV["land"].append((t0 + 5 * BEAT / FPS, 0.55))           # "Real UI."
        EV["pop"].append((t0 + 5 * BEAT / FPS, 784.0, 0.5))      # the toggle appears
        EV["tick"].append((t0 + 6 * BEAT / FPS, 1900, 0.7))      # and turns on
        EV["whoosh"].append((t0 + 8.5 * BEAT / FPS, 0.6, 0.3, -0.4, 0.4))   # the slider slides
        EV["pop"].append((t0 + 10 * BEAT / FPS, 1046.5, 0.5))    # the button
    elif sound == "outro":
        EV["thump"].append((t0, 1.0))
        for i, (d, f) in enumerate(((8, 392.0), (14, 523.3), (19, 659.3))):   # three bubbles rise
            EV["pop"].append((sec(start + d + 6 * i), f, 0.7))
        EV["land"].append((sec(start + 22), 1.0))                # Benthic.
        EV["shimmer"].append((sec(start + 22), 3.2, 0.8))
        EV["tick"].append((sec(start + 74), 1700, 0.6))          # the command
        EV["tick"].append((sec(start + 98), 2200, 0.4))          # the link

# ----- the sounds -----

RNG = np.random.default_rng(3)


def silence():
    return np.zeros((int(round(TOTAL * SR)), 2))


def place(out, at, mono, pan=0.0, gain=1.0):
    i = int(round(at * SR))
    if i >= len(out):
        return
    x = mono[: len(out) - i] * gain
    left, right = np.cos((pan + 1) * np.pi / 4), np.sin((pan + 1) * np.pi / 4)
    out[i : i + len(x), 0] += x * left * 1.414
    out[i : i + len(x), 1] += x * right * 1.414


def svf(x, cutoff, q=0.7, mode="bp"):
    """A state-variable filter whose cutoff (Hz) may change each sample."""
    cutoff = np.broadcast_to(np.asarray(cutoff, dtype=float), x.shape)
    f = 2 * np.sin(np.pi * np.clip(cutoff, 20, SR / 6) / SR)
    damp = 1.0 / q
    low = band = 0.0
    out = np.empty_like(x)
    for n in range(len(x)):
        high = x[n] - low - damp * band
        band += f[n] * high
        low += f[n] * band
        out[n] = band if mode == "bp" else low if mode == "lp" else high
    return out


def t_of(seconds):
    return np.arange(int(seconds * SR)) / SR


def thump(level):
    t = t_of(0.5)
    f = 52 + 40 * np.exp(-t * 26)
    body = np.sin(2 * np.pi * np.cumsum(f) / SR) * np.exp(-t * 11)
    knock = svf(RNG.standard_normal(len(t)) * np.exp(-t * 90), 420, 1.2, "lp") * 0.25
    return (body + knock) * level


def whoosh(seconds, level):
    t = t_of(seconds)
    shape = np.sin(np.pi * np.clip(t / seconds, 0, 1)) ** 1.6
    cut = 500 + 3800 * np.sin(np.pi * np.clip(t / seconds, 0, 1)) ** 2
    return svf(RNG.standard_normal(len(t)), cut, 1.4) * shape * level * 0.9


def tick(freq, level):
    t = t_of(0.06)
    ping = np.sin(2 * np.pi * freq * t) * np.exp(-t * 140)
    click = svf(RNG.standard_normal(len(t)) * np.exp(-t * 600), freq * 1.6, 2.0) * 0.5
    return (ping + click) * level * 0.55


def ting(freq, level):
    t = t_of(1.8)
    modes = [(1.0, 1.0, 2.4), (2.76, 0.45, 4.5), (5.4, 0.22, 8.0), (8.93, 0.1, 13.0)]
    x = sum(a * np.sin(2 * np.pi * freq * r * t) * np.exp(-t * d) for r, a, d in modes)
    return x * np.minimum(1, t / 0.002) * level * 0.45


def pop(freq, level):
    t = t_of(0.16)
    f = freq * (0.55 + 0.45 * (1 - np.exp(-t * 60)))            # a bubble: the pitch rises as it opens
    x = np.sin(2 * np.pi * np.cumsum(f) / SR) * np.exp(-t * 28) * np.minimum(1, t / 0.004)
    return x * level * 0.6


def key(level):
    t = t_of(0.05)
    tone = 2600 + RNG.uniform(-500, 500)
    x = svf(RNG.standard_normal(len(t)) * np.exp(-t * 260), tone, 3.0)
    body = np.sin(2 * np.pi * 180 * t) * np.exp(-t * 90) * 0.3
    return (x + body) * level * 0.7


def land(level):
    """A word landing: a soft low knock with a little air on top, not a trailer boom."""
    t = t_of(0.9)
    air = svf(RNG.standard_normal(len(t)), 5200, 0.8) * np.exp(-t * 9) * 0.25
    tone = np.sin(2 * np.pi * 110 * t) * np.exp(-t * 6) * 0.4
    return (air + tone) * level


def riser(seconds, level):
    t = t_of(seconds)
    u = t / seconds
    noise = svf(RNG.standard_normal(len(t)), 300 + 6000 * u ** 2, 2.0) * u ** 2
    tone = np.sin(2 * np.pi * np.cumsum(220 * 2 ** (2 * u)) / SR) * u ** 3 * 0.25
    return (noise + tone) * level


def swell(seconds, level):
    t = t_of(seconds)
    u = t / seconds
    return svf(RNG.standard_normal(len(t)), 700 + 1500 * u, 1.0) * np.sin(np.pi * u) ** 2 * level * 0.6


def sweep(seconds, level, f0, f1):
    t = t_of(seconds)
    u = t / seconds
    cut = f0 * (f1 / f0) ** u
    return svf(RNG.standard_normal(len(t)), cut, 4.0) * np.sin(np.pi * u) ** 1.5 * level * 0.5


def shimmer(seconds, level):
    t = t_of(seconds)
    chord = [1046.5, 1318.5, 1568.0, 2093.0]
    x = sum(np.sin(2 * np.pi * f * t + i) * (0.5 + 0.5 * np.sin(2 * np.pi * (3 + i) * t)) for i, f in enumerate(chord))
    return x * np.minimum(1, t / 0.35) * np.exp(-t * 1.1) * level * 0.18


# ----- the tracks -----


def track_of(name):
    def build(session):
        out = silence()
        for e in EV[name]:
            if name == "thump":
                place(out, e[0], thump(e[1]))
            elif name == "whoosh":
                at, secs, lvl, p0, p1 = e
                x = whoosh(secs, lvl)
                pans = np.linspace(p0, p1, len(x))
                i = int(round(at * SR))
                x = x[: max(0, len(out) - i)]
                pans = pans[: len(x)]
                out[i : i + len(x), 0] += x * np.cos((pans + 1) * np.pi / 4) * 1.414
                out[i : i + len(x), 1] += x * np.sin((pans + 1) * np.pi / 4) * 1.414
            elif name == "tick":
                place(out, e[0], tick(e[1], e[2]), pan=RNG.uniform(-0.25, 0.25))
            elif name == "ting":
                place(out, e[0], ting(e[1], e[2]), pan=RNG.uniform(-0.3, 0.3))
            elif name == "pop":
                place(out, e[0], pop(e[1], e[2]), pan=RNG.uniform(-0.4, 0.4))
            elif name == "key":
                place(out, e[0], key(e[1]), pan=RNG.uniform(-0.15, 0.15))
            elif name == "land":
                place(out, e[0], land(e[1]))
            elif name == "riser":
                place(out, e[0], riser(e[1], e[2]))
            elif name == "swell":
                place(out, e[0], swell(e[1], e[2]))
            elif name == "sweep":
                place(out, e[0], sweep(e[1], e[2], e[3], e[4]), pan=RNG.uniform(-0.3, 0.3))
            elif name == "shimmer":
                place(out, e[0], shimmer(e[1], e[2]))
        return out

    return build


def air(session):
    """The room: soft, wide air under everything, a little brighter on the day shots."""
    n = len(silence())
    left = svf(RNG.standard_normal(n), 900, 0.6, "lp")
    right = svf(RNG.standard_normal(n), 900, 0.6, "lp")
    t = np.arange(n) / SR
    breathe = 0.75 + 0.25 * np.sin(2 * np.pi * t / 9.0)
    fade = np.minimum(1, t / 1.5) * np.minimum(1, (TOTAL - t) / 0.8)
    return np.stack([left, right], axis=1) * (breathe * fade)[:, None]


session = s = Session(bpm=144, seconds=TOTAL, seed=1, name="sound", target_lufs=-18.0, end_fade=0.6)
s.section("all", int(np.ceil(TOTAL / (4 * 60 / 144))))
s.track("air", air, level=-34, bus="room", fx=[("widen", {"amount": 0.5}), ("hall", {"mix": 0.3})])
s.track("thump", track_of("thump"), level=-25, bus="hits", fx=[("room", {"mix": 0.15})])
s.track("land", track_of("land"), level=-24, bus="hits", fx=[("plate", {"mix": 0.25})])
s.track("whoosh", track_of("whoosh"), level=-25, bus="motion", fx=[("room", {"mix": 0.2})])
s.track("sweep", track_of("sweep"), level=-28, bus="motion", fx=[("hall", {"mix": 0.25})])
s.track("swell", track_of("swell"), level=-27, bus="motion", fx=[("hall", {"mix": 0.3})])
s.track("riser", track_of("riser"), level=-26, bus="motion", fx=[("hall", {"mix": 0.2})])
s.track("tick", track_of("tick"), level=-33, bus="ui", fx=[("room", {"mix": 0.2})])
s.track("key", track_of("key"), level=-32, bus="ui", fx=[("room", {"mix": 0.12})])
s.track("pop", track_of("pop"), level=-27, bus="ui", fx=[("plate", {"mix": 0.2})])
s.track("ting", track_of("ting"), level=-26, bus="glass", fx=[("widen", {"amount": 0.4}), ("hall", {"mix": 0.32})])
s.track("shimmer", track_of("shimmer"), level=-26, bus="glass", fx=[("hall", {"mix": 0.4})])

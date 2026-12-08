"""The promo's drill track: 144 BPM, G minor, 26 bars (43.3 s), its form cut to the film's bars
(promo/remotion/src/final-cut.json). Tymbal has no drill pack; this starts from the trap pack (808,
kit, sounds, mix targets) and plays UK drill on it: the half-time snare with late snares in every
other bar, skippy hats in threes with triplet rolls, rims, long sliding 808s, a dark piano motif over
strings. The film's own sounds (sound.py) ride on top as one track.

    python3 promo/sound/render.py drill

Form, against the cut:
    bars  0-1   the turn            intro: piano and strings, no drums; a beat of silence before the drop
    bars  2-12  Soft. to Night/Day  drop A
    bars 13-15  daylight, blobs     breakdown: rims and soft hats, kalimba answers, no 808
    bars 16-22  screens, bento, code  drop B: claps on the snare, the flute answers an octave up
    bars 23-25  the bubbles         outro: one long 808, the motif slowed, strings
"""

import wave
from pathlib import Path

import numpy as np
from tymbal import genres
from tymbal.compose import chord_notes, midi
from tymbal.core import SR

HERE = Path(__file__).resolve().parent
pack = genres.get("trap")
session = s = pack.session(bpm=144, seed=11, name="drill", end_fade=1.2)
for name, bars in (("intro", 2), ("drop_a", 11), ("breakdown", 3), ("drop_b", 7), ("outro", 3)):
    s.section(name, bars)
INTRO, DROP_A, BREAK, DROP_B, OUTRO = range(0, 2), range(2, 13), range(13, 16), range(16, 23), range(23, 26)
DROPS = list(DROP_A) + list(DROP_B)

# ----- harmony: Gm | Ebmaj7 | Cm | D7b9, one chord a bar -----
CHORDS = [("G2", "m"), ("Eb2", "maj7"), ("C3", "m"), ("D2", "7b9")]

# One motif, the same rhythm each bar, its top following the chord; the ending changes every fourth bar.
MOTIF = [
    [(0, 2, "G4", 0.9), (2, 1, "Bb4", 0.7), (3, 2, "D5", 0.85), (6, 2, "Eb5", 0.8), (8, 3, "D5", 0.9), (11, 1, "Bb4", 0.65), (12, 4, "A4", 0.8)],
    [(0, 2, "G4", 0.9), (2, 1, "Bb4", 0.7), (3, 2, "Eb5", 0.85), (6, 2, "F5", 0.8), (8, 3, "Eb5", 0.9), (11, 1, "D5", 0.65), (12, 4, "Bb4", 0.8)],
    [(0, 2, "G4", 0.9), (2, 1, "C5", 0.7), (3, 2, "Eb5", 0.85), (6, 2, "G5", 0.8), (8, 3, "F5", 0.9), (11, 1, "Eb5", 0.65), (12, 4, "D5", 0.8)],
    [(0, 2, "F#4", 0.9), (2, 1, "A4", 0.7), (3, 2, "C5", 0.85), (6, 2, "Eb5", 0.85), (8, 3, "D5", 0.9), (11, 1, "C5", 0.65), (12, 2, "A4", 0.75), (14, 2, "F#4", 0.8)],
]


def up(notes, semis=12, keep=None):
    return [(st, ln, midi(p) + semis, v) for st, ln, p, v in notes if keep is None or st in keep]


piano = pack.part(s, "keys", name="piano", preset="piano", level=-19.0)
for bar in list(INTRO) + DROPS:
    piano.at(bar, MOTIF[bar % 4])
for i, bar in enumerate(OUTRO):                       # the outro: the motif's first half, slowed
    piano.at(bar, [(st * 2, ln * 2, p, v * 0.8) for st, ln, p, v in MOTIF[i % 4] if st < 8])
piano.gain([(0, -9), (s.at(1, 12), -4), (s.at(2, 0), 0)])   # the intro opens up into the drop

strings = pack.part(s, "pad", name="strings", preset="strings_section", level=-25.0,
                    extra_fx=[("highpass", {"fc": 260, "order": 2}), ("widen", {"amount": 0.45})])
for bar in range(26):
    root, q = CHORDS[bar % 4] if bar not in OUTRO else CHORDS[0]
    strings.at(bar, chord_notes(root.replace("2", "3"), q, 0, 16, 0.6))

kalimba = pack.part(s, "keys", name="kalimba", preset="keys_modal_kalimba", level=-22.0)
for bar in BREAK:                                     # the daylight shots and the blobs: lighter, higher
    kalimba.at(bar, up(MOTIF[bar % 4], 12, keep=(0, 3, 6, 8, 12, 14)))

flute = pack.part(s, "lead", name="flute", preset="flute", level=-24.0)
for bar in DROP_B:                                    # drop B: the answer an octave up, second half of the bar
    flute.at(bar, up(MOTIF[bar % 4], 12, keep=(8, 11, 12, 14)))

# ----- 808: long notes sliding between roots and fifths (5th item True: glide into the note) -----
LINES = [
    [(0, 6, "G1", 1.0), (6, 2, "G1", 0.85), (8, 3, "D2", 0.9, True), (11, 3, "G1", 0.9, True), (14, 2, "Bb1", 0.85)],
    [(0, 6, "Eb1", 1.0), (7, 3, "Eb1", 0.85), (10, 3, "Bb1", 0.9, True), (13, 3, "G1", 0.9, True)],
    [(0, 5, "C2", 1.0), (5, 3, "C2", 0.85), (8, 4, "G1", 0.9, True), (12, 4, "Eb2", 0.9, True)],
    [(0, 6, "D2", 1.0), (6, 2, "D2", 0.85), (8, 4, "A1", 0.9, True), (12, 4, "D2", 0.9, True)],
]
bass = pack.part(s, "bass", name="808", preset="bass_808", level=-16.0)
for bar in DROPS:
    bass.at(bar, LINES[bar % 4])
bass.at(OUTRO[0], [(0, 40, "G1", 1.0)])               # one long note under the bubbles

# ----- drums: UK drill on the trap kit -----
kick = ["x.........x.....", "x......x...x....", "x.........x..x..", "x......x........"]
snare = ["........x.......", "........x....x..", "........x.......", "........x...x..x"]
hat = ["x..x..x.x..x..x.", "x..x..x...x.x..x", "x..x..x.x..x.x..", "x..x..x...x..x.."]
rim = ["...x......x.....", "......x.......x."]
pack.drums(s, {"kick": kick, "snare": snare, "hat": hat, "rim": rim,
               "open_hat": ["................", "..............x.", "................", "......x........."]},
           bars=DROPS, presets={"hat": "hat_trap"}, levels={"kick": -18.5})
pack.drums(s, {"clap": ["........x.......", "........x....x.."]}, bars=DROP_B)
pack.drums(s, {"rim": ["...o......o.....", "......o...o...o."], "hat": ["o...o..o..o...o.", "o..o...o..o..o.."]},
           bars=BREAK, presets={"hat": "hat_trap"})        # ghost notes: the same kit, played softly

h = s.tracks["hat"]
for i, bar in enumerate(DROPS):                        # the rolls: a different one each bar, velocity ramping
    kind = i % 4
    if kind == 1:
        h.hits([(12 + k * 2 / 3, 0.45 + 0.12 * k) for k in range(6)], bars=[bar])     # triplet eighths, rising
    elif kind == 2:
        h.hits([(6 + k * 1 / 3, 0.8 - 0.06 * k) for k in range(6)], bars=[bar])       # sixteenth triplets, falling
    elif kind == 3:
        h.hits([(13 + k * 0.5, 0.3 + 0.15 * k) for k in range(5)], bars=[bar])        # 32nds into the turn

# Holes before the sections: the last beat of the intro is silence (it already is); the drums stop on
# the last beat of drop A and of drop B, so the next bar lands.
for bar in (12, 22):
    cut_from = s.at(bar, 12)
    cut_to = s.at(bar + 1, 0)
    for name in ("kick", "snare", "hat", "rim", "open_hat", "clap"):
        if name in s.tracks:
            s.tracks[name].gain([(cut_from - 0.01, 0), (cut_from, -60), (cut_to - 0.005, -60), (cut_to, 0)])
bass.gain([(s.at(22, 12) - 0.01, 0), (s.at(22, 12), -60), (s.at(23, 0) - 0.005, -60), (s.at(23, 0), 0)])


# ----- the film's own sounds on top -----

def film_sounds(session):
    path = HERE / "out" / "sound" / "sound.wav"
    with wave.open(str(path)) as w:
        assert w.getframerate() == SR
        x = np.frombuffer(w.readframes(w.getnframes()), "<i2").reshape(-1, 2) / 32768.0
    n = int(round(session.seconds * SR))
    out = np.zeros((n, 2))
    out[: min(n, len(x))] = x[:n]
    return out


s.track("film", film_sounds, level=-21.0, bus="film")

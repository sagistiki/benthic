"""The final promo, put together from promo/remotion/src/final-cut.json.

Remotion renders its own shots (the turn, the six screens, the outro) one range at a time; the kit's
shots come frame for frame from the kit film's parts (promo/film/parts, made by
`cargo test -p benthic-gallery --test promo_film -- --ignored`), cut and sped by ffmpeg. Then all of it
is joined, with the sound from promo/sound (sound.wav) laid under it.

    python3 promo/final/build.py            # everything
    python3 promo/final/build.py --only 5   # one shot again (by its number in the cut)
    python3 promo/final/build.py --audio drill   # with the drill track (promo/sound/drill.py)

Writes promo/final/benthic-promo.mp4 (1920x1080, 60 fps, with sound). Parts go to promo/final/parts/.
"""

import json
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
PROMO = HERE.parent
REMOTION = PROMO / "remotion"
CUT = json.loads((REMOTION / "src" / "final-cut.json").read_text())
CLIPS = PROMO / "film" / "parts"
PARTS = HERE / "parts"
BAR = 100  # frames: 144 BPM at 60 fps
ENCODE = ["-c:v", "libx264", "-pix_fmt", "yuv420p", "-crf", "16", "-preset", "medium", "-r", "60"]


def run(args, cwd=None):
    out = subprocess.run(args, cwd=cwd, capture_output=True, text=True)
    if out.returncode != 0:
        sys.exit(f"failed: {' '.join(map(str, args))}\n{out.stdout[-2000:]}\n{out.stderr[-2000:]}")


def frames(path):
    out = subprocess.run(
        ["ffprobe", "-v", "error", "-count_frames", "-select_streams", "v:0",
         "-show_entries", "stream=nb_read_frames", "-of", "csv=p=0", str(path)],
        capture_output=True, text=True)
    return int(out.stdout.strip().split(",")[0])


def shots():
    at = 0
    for i, s in enumerate(CUT["shots"]):
        length = s["bars"] * BAR
        yield i, s, at, length
        at += length


def bundle():
    out = PARTS / "bundle"
    if not (out / "index.html").exists():
        run(["npx", "remotion", "bundle", "src/index.ts", "--out-dir", str(out)], cwd=REMOTION)
    return out


def remotion_shot(i, at, length):
    out = PARTS / f"{i:02d}.mp4"
    run(["npx", "remotion", "render", str(bundle()), "BenthicFinal", str(out),
         f"--frames={at}-{at + length - 1}", "--crf=16", "--concurrency=4",
         '--props={"withSound":false,"clips":false}', "--log=error"], cwd=REMOTION)
    return out


def clip_shot(i, s, length):
    out = PARTS / f"{i:02d}.mp4"
    src = CLIPS / f"{s['clip']}.mp4"
    start, rate = s.get("from", 0), s.get("rate", 1)
    need = start + length * rate
    assert frames(src) >= need, f"{src.name} has too few frames for shot {i}"
    # Frames [start, start + length * rate) of the clip, every `rate`-th one: sped up without blending.
    vf = f"select='between(n\\,{start}\\,{need - 1})*not(mod(n-{start}\\,{rate}))',setpts=N/60/TB"
    run(["ffmpeg", "-y", "-loglevel", "error", "-i", str(src), "-vf", vf, "-frames:v", str(length), *ENCODE, "-an", str(out)])
    return out


def main():
    PARTS.mkdir(parents=True, exist_ok=True)
    only = int(sys.argv[sys.argv.index("--only") + 1]) if "--only" in sys.argv else None
    parts = []
    for i, s, at, length in shots():
        out = PARTS / f"{i:02d}.mp4"
        if only is None or only == i or not out.exists():
            out = clip_shot(i, s, length) if s["kind"] == "clip" else remotion_shot(i, at, length)
            n = frames(out)
            assert n == length, f"shot {i} ({s.get('name') or s.get('headline')}): {n} frames, not {length}"
            print(f"shot {i:02d} {s['kind']:8s} {length} frames  ok", flush=True)
        parts.append(out)
    total = sum(s["bars"] for s in CUT["shots"]) * BAR
    joined = PARTS / "joined.mp4"
    # The concat filter, each part's clock reset: the parts' own timestamps differ (Remotion's and ffmpeg's).
    inputs = [a for p in parts for a in ("-i", str(p))]
    chain = "".join(f"[{k}:v]setpts=N/60/TB,format=yuv420p[v{k}];" for k in range(len(parts)))
    chain += "".join(f"[v{k}]" for k in range(len(parts))) + f"concat=n={len(parts)}:v=1:a=0[out]"
    run(["ffmpeg", "-y", "-loglevel", "error", *inputs, "-filter_complex", chain, "-map", "[out]", *ENCODE, str(joined)])
    assert frames(joined) == total, f"joined: {frames(joined)} frames, not {total}"
    # --audio drill: the drill track (with the film's sounds in it); by default the film's sounds alone.
    audio = sys.argv[sys.argv.index("--audio") + 1] if "--audio" in sys.argv else "sound"
    sound = PROMO / "sound" / "out" / audio / f"{audio}.wav"
    film = HERE / ("benthic-promo.mp4" if audio == "sound" else f"benthic-promo-{audio}.mp4")
    if sound.exists():
        run(["ffmpeg", "-y", "-loglevel", "error", "-i", str(joined), "-i", str(sound), "-c:v", "copy",
             "-c:a", "aac", "-b:a", "256k", "-shortest", "-movflags", "+faststart", str(film)])
    else:
        run(["ffmpeg", "-y", "-loglevel", "error", "-i", str(joined), "-c", "copy", "-movflags", "+faststart", str(film)])
        print("no sound yet: the film is silent")
    print(f"{film}  {total} frames, {total / 60:.2f} s")


if __name__ == "__main__":
    main()

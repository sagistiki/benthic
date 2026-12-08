"""Renders promo/sound/<name>.py (sound by default, or drill) to promo/sound/out/<name>/<name>.wav and
report.json, without stems (the disk is small). `python3 promo/sound/render.py [name]`"""
import json
import runpy
import wave
import sys
from pathlib import Path

import numpy as np
from tymbal.core import SR

HERE = Path(__file__).resolve().parent
NAME = sys.argv[1] if len(sys.argv) > 1 else "sound"
out = HERE / "out" / NAME
out.mkdir(parents=True, exist_ok=True)
session = runpy.run_path(str(HERE / f"{NAME}.py"))["session"]
result = session.render()
mix = np.clip(result.mix, -1, 1)
with wave.open(str(out / f"{NAME}.wav"), "wb") as w:
    w.setnchannels(2)
    w.setsampwidth(2)
    w.setframerate(SR)
    w.writeframes((mix * 32767).astype("<i2").tobytes())
report = {k: v for k, v in result.report.items() if k != "stems"}
report["stems"] = {k: {"lufs": round(v.get("lufs", 0), 1), "peak": round(v.get("peak_db", v.get("peak", 0)), 1)} if isinstance(v, dict) else v for k, v in result.report.get("stems", {}).items()}
(out / "report.json").write_text(json.dumps(report, indent=1, default=str))
print(json.dumps({k: report[k] for k in ("seconds", "lufs", "true_peak_db", "limiter_reduction_db", "crest_db", "width", "bands", "problems") if k in report}, indent=1, default=str))
print(json.dumps(report["stems"], default=str))

#!/usr/bin/env python3
"""Every movement of every pet on one page, to look through by eye: `python3 kod/araclar/gallery.py OUT [pet ...]`

Writes OUT/index.html (one file, pictures inside): each clip as it plays and as a strip of frames on one ground line, with what
the numbers find odd. The numbers only say where to look first; a jump can be part of the pose. OUT never goes into git.
OUT/suspects.json holds the same list for a script or an agent.
"""
import argparse
import base64
import html
import io
import json
import sys
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parents[2]
BACK = (196, 208, 222)
# From here on a change between two frames that follow each other is listed.
AREA = 1.40      # the outline covers so many times more or less
SLIP = 9.0       # px the middle of the body moves sideways
COLOUR = 16.0    # mean colour distance (0..255) of the pixels both frames cover
EDGE = 3         # pixels on the left, right or upper edge of the frame
# These move or change their outline on purpose.
MOVES = ("walk", "run", "stalk", "panic", "fly", "dive", "strafe", "pounce", "takeoff", "land", "roll", "bellyroll", "drop", "lift", "chute", "ride")


def frames_of(folder, clip):
    sheet = np.asarray(Image.open(folder / clip["sheet"]).convert("RGBA"))
    # `order`: which picture of the sheet each frame shows.
    w, order = clip["frame_w"], clip.get("order") or range(clip["frame_count"])
    return [sheet[:, i * w:(i + 1) * w] for i in order]


def durations(clip):
    d = clip.get("frame_durations") or []
    return [int(d[i]) if i < len(d) else int(clip.get("frame_ms", 100)) for i in range(clip["frame_count"])]


def odd(name, clip, frames):
    """[(how bad, frame, text)] of one clip."""
    out = []
    masks = [f[..., 3] > 60 for f in frames]
    for i, m in enumerate(masks):
        touch = int(m[:, 0].sum() + m[:, -1].sum() + m[0].sum())
        if touch >= EDGE:
            out.append((touch / EDGE, i, f"{touch} px on the edge of the frame"))
    pairs = [(i - 1, i) for i in range(1, len(frames))] + ([(len(frames) - 1, 0)] if clip.get("loop") and len(frames) > 2 else [])
    for a, b in pairs:
        ma, mb = masks[a], masks[b]
        sa, sb = int(ma.sum()), int(mb.sum())
        if not sa or not sb:
            out.append((9.0, b, "empty frame"))
            continue
        ratio = max(sa, sb) / min(sa, sb)
        if ratio > AREA:
            out.append((ratio / AREA, b, f"outline {ratio:.2f} times {'larger' if sb > sa else 'smaller'}"))
        # The lower half says where the body is: heads and tails move.
        low = [np.nonzero(m[clip["ground_y"] - 40:clip["ground_y"]])[1] for m in (ma, mb)]
        if len(low[0]) and len(low[1]) and not name.startswith(MOVES):
            slip = float(low[1].mean() - low[0].mean())
            if abs(slip) > SLIP:
                out.append((abs(slip) / SLIP, b, f"body {abs(slip):.0f} px to the {'right' if slip > 0 else 'left'}"))
        both = ma & mb
        if both.sum() > 200:
            tone = np.abs(frames[a][both][:, :3].astype(float).mean(0) - frames[b][both][:, :3].astype(float).mean(0)).mean()
            if tone > COLOUR:
                out.append((tone / COLOUR, b, f"colour {tone:.0f} off"))
    return sorted(out, key=lambda o: -o[0])


def on_ground(frame, clip, up, down):
    """The frame over the ground line, on the plain back, at twice the size."""
    w, g = clip["frame_w"], clip["ground_y"]
    tall = Image.new("RGB", (w, up + down), BACK)
    pic = Image.fromarray(frame, "RGBA")
    tall.paste(pic, (0, up - g), pic)
    return tall.resize((w * 2, (up + down) * 2), Image.NEAREST)


def as_data(save, kind):
    b = io.BytesIO()
    save(b)
    return f"data:image/{kind};base64,{base64.b64encode(b.getvalue()).decode()}"


def page(pets, root=None):
    root = root or ROOT
    parts, suspects = [], []
    for pet in pets:
        folder = root / "kediler" / pet / "paketler" / "temel"
        clips = json.loads((folder / "runtime.json").read_text(encoding="utf-8"))["clips"]
        parts.append(f"<h2 id='{pet}'>{html.escape(pet)} <small>{len(clips)} clips</small></h2>")
        for name in sorted(clips):
            clip = clips[name]
            frames = frames_of(folder, clip)
            found = odd(name, clip, frames)
            suspects += [{"pet": pet, "clip": name, "frame": f, "what": t, "score": round(s, 2)} for s, f, t in found]
            up, down = clip["ground_y"], clip["frame_h"] - clip["ground_y"]
            pics = [on_ground(f, clip, up, down) for f in frames]
            ms = durations(clip)
            strip = Image.new("RGB", (sum(p.width for p in pics) + 4 * (len(pics) - 1), pics[0].height), (120, 130, 145))
            x = 0
            for p in pics:
                strip.paste(p, (x, 0))
                x += p.width + 4
            small = [p.convert("P", palette=Image.ADAPTIVE, colors=96) for p in pics]
            film = as_data(lambda b: small[0].save(b, "GIF", save_all=True, append_images=small[1:], duration=[max(20, m) for m in ms], loop=0), "gif")
            line = as_data(lambda b: strip.convert("P", palette=Image.ADAPTIVE, colors=128).save(b, "PNG"), "png")
            notes = "".join(f"<li>frame {f}: {html.escape(t)}</li>" for _, f, t in found[:6])
            parts.append(f"<section class='{'odd' if found else 'fine'}'><h3>{html.escape(name)} <small>{len(frames)} frames, {sum(ms)} ms"
                         f"{', loop' if clip.get('loop') else ''}</small></h3><div class=row><img loading=lazy src='{film}'><div class=strip><img loading=lazy src='{line}'></div></div>"
                         f"{'<ul>' + notes + '</ul>' if notes else ''}</section>")
    suspects.sort(key=lambda s: -s["score"])
    head = """<!doctype html><meta charset=utf-8><title>Clips</title><style>body{font:15px system-ui;margin:24px;background:#f4f5f7;color:#222}
section{background:#fff;border-radius:10px;padding:10px 14px;margin:10px 0;border-left:5px solid #ddd}.odd{border-color:#e08a28}h3{margin:0 0 8px;font-size:15px}
small{color:#777;font-weight:400}.row{display:flex;gap:12px;align-items:end}.strip{overflow-x:auto}img{display:block}ul{margin:8px 0 0;color:#9a4b00}
label{position:sticky;top:0;background:#f4f5f7;display:block;padding:8px 0}body:has(#only:checked) .fine{display:none}</style>"""
    links = " ".join(f"<a href='#{p}'>{p}</a>" for p in pets)
    return head + f"<h1>Clips</h1><p>{links}</p><label><input type=checkbox id=only> only those with a note ({sum('class=' in p and 'odd' in p[:20] for p in parts)})</label>" + "".join(parts), suspects


def sheets(pets, out, wide=1560, tall=1500):
    """Strips under each other with their names, as plain pictures: for an agent that cannot open the page. Without the left sides."""
    n = 0
    for pet in pets:
        folder = ROOT / "kediler" / pet / "paketler" / "temel"
        clips = json.loads((folder / "runtime.json").read_text(encoding="utf-8"))["clips"]
        sheet, y, part = Image.new("RGB", (wide, tall), (255, 255, 255)), 0, 1
        for name in sorted(c for c in clips if not (c.endswith("_left") and c[:-5] + "_right" in clips)):
            clip = clips[name]
            pics = [on_ground(f, clip, clip["ground_y"], clip["frame_h"] - clip["ground_y"]) for f in frames_of(folder, clip)]
            k = min(1.0, (wide - 4 * len(pics)) / sum(p.width for p in pics), 210 / pics[0].height)
            pics = [p.resize((max(1, int(p.width * k)), max(1, int(p.height * k)))) for p in pics]
            if y + pics[0].height + 20 > tall:
                sheet.crop((0, 0, wide, y)).save(out / f"{pet}_{part}.png")
                sheet, y, part, n = Image.new("RGB", (wide, tall), (255, 255, 255)), 0, part + 1, n + 1
            ImageDraw.Draw(sheet).text((4, y + 4), f"{name}  ({len(pics)} frames)", fill=(0, 0, 0))
            x = 0
            for p in pics:
                sheet.paste(p, (x, y + 18))
                x += p.width + 4
            y += pics[0].height + 24
        sheet.crop((0, 0, wide, max(1, y))).save(out / f"{pet}_{part}.png")
        n += 1
    return n


def main(args=None):
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("out", type=Path)
    ap.add_argument("pets", nargs="*")
    a = ap.parse_args(args)
    pets = a.pets or sorted(p.name for p in (ROOT / "kediler").iterdir() if (p / "paketler/temel/runtime.json").exists())
    out = a.out.resolve()
    if ROOT in out.parents or out == ROOT:
        sys.exit("OUT has to be outside the repository.")
    out.mkdir(parents=True, exist_ok=True)
    text, suspects = page(pets)
    pages = sheets(pets, out)
    (out / "index.html").write_text(text, encoding="utf-8")
    (out / "suspects.json").write_text(json.dumps(suspects, indent=1, ensure_ascii=False), encoding="utf-8")
    print(f"{out / 'index.html'}: {len(text) // 1_000_000} MB, {len(suspects)} notes, {pages} contact sheets. The first ones:")
    for s in suspects[:12]:
        print(f"  {s['pet']} {s['clip']} frame {s['frame']}: {s['what']}")


if __name__ == "__main__":
    main()

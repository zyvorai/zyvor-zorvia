#!/usr/bin/env python3
"""Regenerates the SVGs in brand/ (stdlib only):  python3 brand/generate.py

The wordmark is hand-drawn monoline strokes, so no font is needed and it renders the same everywhere.
Orange is the one brand accent (only the v in the wordmark). Ink and the dark tile are the only other colours.
"""
import pathlib

OUT = pathlib.Path(__file__).resolve().parent
ORANGE = "#f97316"
INK = "#1d1d1f"
SNOW = "#f5f5f7"
TILE = "#0f0f12"
NS = 'xmlns="http://www.w3.org/2000/svg"'


def write(name, body):
    (OUT / name).write_text(body.strip() + "\n")


def wordmark(ink, acc, title="Zorvia"):
    return f"""<svg {NS} viewBox="-3 -9 392 98" role="img" aria-label="{title}" fill="none" stroke-width="12" stroke-linecap="round" stroke-linejoin="round">
  <title>{title}</title>
  <g stroke="{ink}"><path d="M8 24H58L8 76H58"/><circle cx="112" cy="50" r="28"/><path d="M166 24V76M166 48Q166 24 194 26"/><path d="M298 24V76"/><circle cx="352" cy="50" r="28"/><path d="M380 24V76"/></g>
  <path stroke="{acc}" d="M220 24L246 76L272 24"/>
  <circle cx="298" cy="2" r="6" fill="{ink}" stroke="none"/>
</svg>"""


def tile(inner, title, radius=116, bg=TILE):
    return f"""<svg {NS} viewBox="0 0 512 512" role="img" aria-label="{title}">
  <title>{title}</title>
  <rect width="512" height="512" rx="{radius}" fill="{bg}"/>
  {inner}
</svg>"""


def zo(stroke=56, scale=1.0, half=120):
    # The tile mark: one z, three strokes, the diagonal in the accent. Centred on 256,256.
    t = f'transform="translate(256 256) scale({scale}) translate(-256 -256)"' if scale != 1 else ""
    x0, x1, y0, y1 = 256 - half, 256 + half, 256 - 100, 256 + 100
    return (f'<g {t} fill="none" stroke-linecap="round" stroke-linejoin="round" stroke-width="{stroke}">'
            f'<path d="M{x0} {y0}H{x1}" stroke="{SNOW}"/><path d="M{x1} {y0}L{x0} {y1}" stroke="{ORANGE}"/>'
            f'<path d="M{x0} {y1}H{x1}" stroke="{SNOW}"/></g>')


def z_strokes(ink, acc):
    return (f'<g fill="none" stroke-width="46" stroke-linecap="round" stroke-linejoin="round">'
            f'<path d="M130 150H382" stroke="{ink}"/><path d="M382 150L130 362" stroke="{acc}"/><path d="M130 362H382" stroke="{ink}"/></g>')


# Wordmark: light page, dark page, one colour.
write("wordmark.svg", wordmark(INK, ORANGE))
write("wordmark-dark.svg", wordmark(SNOW, ORANGE))
write("wordmark-mono.svg", wordmark("currentColor", "currentColor"))

# App icon (one z on a dark tile), the favicon (heavier strokes for 16 px) and a maskable variant (full bleed, safe zone).
write("icon.svg", tile(zo(), "Zorvia"))
write("favicon.svg", tile(zo(stroke=76, half=124), "Zorvia", radius=112))
write("icon-maskable.svg", f"""<svg {NS} viewBox="0 0 512 512" role="img" aria-label="Zorvia"><title>Zorvia</title><rect width="512" height="512" fill="{TILE}"/>{zo(scale=0.78)}</svg>""")

# In-app z (no tile): follows the page ink; diagonal in the accent.
write("icon-z.svg", f"""<svg {NS} viewBox="0 0 512 512" role="img" aria-label="Zorvia"><title>Zorvia</title>{z_strokes(INK, ORANGE)}</svg>""")
write("icon-z-dark.svg", f"""<svg {NS} viewBox="0 0 512 512" role="img" aria-label="Zorvia"><title>Zorvia</title>{z_strokes(SNOW, ORANGE)}</svg>""")
write("icon-z-mono.svg", f"""<svg {NS} viewBox="0 0 512 512" role="img" aria-label="Zorvia"><title>Zorvia</title>{z_strokes("currentColor", "currentColor")}</svg>""")

# Secondary tile (z and the dot) for avatars and profile images.
write("icon-z-dot.svg", tile(
    f'<path d="M150 176H362L150 340H362" fill="none" stroke="{SNOW}" stroke-width="44" stroke-linecap="round" stroke-linejoin="round"/>'
    f'<circle cx="372" cy="150" r="26" fill="{ORANGE}"/>', "Zorvia"))

# Loading and empty-state glyph: the v and the i-dot, from the wordmark.
write("glyph-v.svg", f"""<svg {NS} viewBox="0 0 512 512" role="img" aria-label="Zorvia"><title>Zorvia</title><path d="M142 190L256 370L370 190" fill="none" stroke="{ORANGE}" stroke-width="46" stroke-linecap="round" stroke-linejoin="round"/><circle cx="256" cy="130" r="27" fill="{ORANGE}"/></svg>""")
# Shared tokens: one source, copied where the console and the site import them.
import shutil
for dest in ("../web/src/styles/brand-tokens.css", "../website/src/css/brand-tokens.css"):
    shutil.copyfile(OUT / "tokens.css", (OUT / dest).resolve())
print("wrote", len(list(OUT.glob("*.svg"))), "svgs in", OUT)

# Zorvia brand

The name is the logo. The wordmark is a hand-drawn monoline "zorvia" in round strokes, with only the **v** in orange. The small marks are cut from the same letters, so every size reads as the same brand.

| File | What it is | Use |
| --- | --- | --- |
| `wordmark.svg`, `wordmark-dark.svg` | Primary logo, for light and dark pages | Headers, README, docs, decks |
| `wordmark-mono.svg` | One colour (`currentColor`) | Print, stamps, single-colour placements |
| `icon.svg` | One **z** (diagonal in orange) on a near-black tile | App icon, avatars, store listings |
| `favicon.svg` | Same, with heavier strokes | Browser tab (readable at 16 px) |
| `icon-maskable.svg` | Same, full bleed with a safe zone | Android/PWA maskable icon, apple-touch icon |
| `icon-z.svg`, `icon-z-dark.svg`, `icon-z-mono.svg` | The **z** with no tile, diagonal in orange | In-app chrome, the console top bar |
| `icon-z-dot.svg` | **z** and the orange dot, on a tile | Secondary tile for profile images |
| `glyph-v.svg` | The orange **v** and dot | Loading and empty states, patterns |
| `tokens.css` | Colour, type, radius, spacing and motion tokens | The one source for the console and the site |

Everything but `tokens.css` is generated: edit `generate.py` and run `python3 brand/generate.py`. It also copies `tokens.css` to `web/src/styles/brand-tokens.css` and `website/src/css/brand-tokens.css`. PNG and `.icns` icons come from `node brand/build-icons.mjs` (needs `web/node_modules`, Playwright's Chromium and macOS `iconutil`); it rewrites `desktop/src-tauri/icons/*` and `web/public/apple-touch-icon.png`.

## Colour

| Token | Value | Role |
| --- | --- | --- |
| `--zb-brand` | `#f97316` | The one brand accent. Logo, highlights, empty states, the active wizard step |
| `--zb-ink` | `#1d1d1f` | Text and strokes on light |
| `--zb-snow` | `#f5f5f7` | Text and strokes on dark |
| `--zb-tile` | `#0f0f12` | App icon tile |
| `--zb-action` | `#0071e3` | Buttons and links: blue stays the colour of "you can act here" |

Text on an orange fill is `--zb-on-brand` (`#1a0a00`, about 7:1). White on orange is 2.8:1 and fails.

## Rules

- Clear space: the height of the "o" on every side of the wordmark. Minimum size: 64 px wide for the wordmark, 16 px for the favicon.
- Orange is a brand accent, not a status colour. State colours (green, blue, amber, grey, red) keep their meaning everywhere.
- Do not recolour the wordmark, add a gradient, outline it, stretch it, or retype it in a font. Use the SVG.
- On a photo or a busy background, use `wordmark-mono.svg` in white or black.

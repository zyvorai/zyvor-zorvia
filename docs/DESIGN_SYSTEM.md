# Design system

One set of tokens serves the console (`web/`) and the website (`website/`). They live in `brand/tokens.css`; `python3 brand/generate.py` copies the file to both apps, so there is a single place to change a colour. See `brand/README.md` for the logo set.

## Tokens

| Group | Prefix | Examples |
| --- | --- | --- |
| Brand | `--zb-brand`, `--zb-on-brand`, `--zb-ink`, `--zb-snow` | One orange accent on neutral ink |
| State | `--zb-ok`, `--zb-info`, `--zb-warn`, `--zb-bad`, `--zb-idle` | Running, changing, paused, failed, stopped. Same meaning on every page |
| Type | `--zb-font-display`, `--zb-font-mono`, `--zb-text-xs` to `--zb-text-3xl` | System SF stack with Inter as fallback; tight tracking on headings |
| Shape | `--zb-radius-sm`, `--zb-radius`, `--zb-radius-lg`, `--zb-radius-pill` | 10, 14, 22 px and a pill |
| Space | `--zb-space-1` to `--zb-space-12` | 4 to 48 px |
| Motion | `--zb-ease`, `--zb-dur-fast`, `--zb-dur`, `--zb-dur-slow` | Durations drop to 0 under `prefers-reduced-motion` |

Dark values are set on `[data-theme='dark']`.

## Aliases

The console keeps its older `--zf-*` tokens in `main.css` so pages can move over gradually. `web/src/styles/tokens.css` maps the `--zs-*` names onto the brand tokens. New code should use `--zb-*` directly.

## Colour rules

- **Orange** (`--zb-brand`) marks the brand: logo, the active wizard step, dashboard tile accents, the sign-in button. It is not a status colour.
- **Blue** (`--zf-cta`, `--zb-action`) stays the colour of actions and links.
- Text on orange uses `--zb-on-brand`; white on orange does not reach 4.5:1.
- Charts use the state colours for status and `CHART_BRAND_STOPS` for brand-neutral series.

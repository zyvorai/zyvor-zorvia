# Zorvia design system

How the console (`web/`) and the site (`website/`) look and why. Brand rules live in [`brand/README.md`](../brand/README.md).

## Colour

| Role | Console | Site |
| --- | --- | --- |
| Brand gradient | `#6a5cff` → `#2f7bff` → `#00c2ff` (`--zs-accent`) | `--zv-grad` |
| Primary (light) | `--zf-cta` `#0071e3` for filled buttons | `#3b49df` |
| Primary (dark) | filled buttons keep `--zf-cta`; text links `--zf-link` | `#8f9bff` |
| Dark surface | console `--zf-*` dark tokens | `#0b0d14`, raised `#12151f` |

**State colours** mean the same everywhere: green running, blue changing, amber paused or pending, grey stopped or idle, red failed.
They are `--zs-ok`, `--zs-info`, `--zs-warn`, `--zs-idle`, `--zs-bad` in `web/src/styles/tokens.css`, and `StatusBadge` is their only
consumer for per-VM state. Stopped is grey, not red: red is reserved for failure.

White text on a filled control must reach 4.5:1. The dark-theme link blue and red are too light for fills, so `tokens.css` swaps in
darker fills there.

## Layout and shape

- One content frame (`.console-frame`, max 1360 px) and one page title scale (`.page-hero-title`, 1.9 to 2.6 rem, weight 700, tracking -0.035em).
- Radius scale: controls 10 to 12 px, cards 18 px, empty states 20 px.
- The top bar is 56 px (`--console-topbar-height`), glass, with pill navigation from 1024 px up.
- Empty states use `EmptyState` (icon tile, title, one sentence, one action).

## Files

| File | Holds |
| --- | --- |
| `web/src/styles/tokens.css` | `--zs-*` state palette, dark-theme fill fixes |
| `web/src/styles/main.css` | older `--zf-*` tokens and the `.zf-*` component classes |
| `web/src/styles/topbar.css`, `vmlist.css`, `dashboard.css` | redesigned surfaces |
| `web/src/styles/polish.css` | shared page frame, titles, radii, empty states, tables |
| `website/src/css/custom.css` | site palette and hero typography |

## Rules of thumb

- Prefer a token over a hex value. New colours need a light and a dark value.
- Never signal state by colour alone; badges carry a label.
- Every form control needs a label (`aria-label` is fine for compact toolbars). The audit uses axe (WCAG A and AA) in light and dark.
- Respect `prefers-reduced-motion`.

# Social assets

Rebuildable cards for README, docs Open Graph, and LinkedIn/X. Story matches the README “What you get” five-step strip (Create → Day-2 → Access → Guard → Audit).

| File | Size | Use |
|------|------|-----|
| `zorvia-share-card.png` | 1200×630 | README hero (light), docs site `themeConfig.image`, Twitter/OG |
| `zorvia-share-card-dark.png` | 1200×630 | README hero for dark themes (`<picture>` `prefers-color-scheme: dark`) |
| `zorvia-social-card.jpg` | 1600×900 | LinkedIn / X posts |
| `zorvia-share-card.html` · `zorvia-share-card-dark.html` · `zorvia-social-card.html` | sources | Edit HTML, then rebuild |

## Palette

Follows `brand/README.md` and `brand/tokens.css`. Dark cards sit on the tile colour `#0f0f12` with snow `#f5f5f7` text,
secondary `#a1a1aa`, and a faint orange glow. The light share card uses `#f5f5f7` with ink `#1d1d1f`. Orange `#f97316` is
the one accent (emphasis, number badges, solid chips); on light backgrounds emphasis text uses `#c2410c` for contrast.
Any text on an orange fill is `#1a0a00` (white would be 2.8:1). The logo is the inline SVG wordmark from `brand/`, never
retyped or recoloured. System font stack only (SF on a Mac), no external fonts.

## Rebuild

```bash
./docs/social/build-social-cards.sh
```

macOS only: needs Google Chrome (default `/Applications/Google Chrome.app`, override with `CHROME=/path/to/chrome`) and
`sips`; the scripts exit on other systems. `build-social-cards.sh` renders the three cards above;
`build-hero-dark.sh` renders `zorvia-hero-dark.jpg` (2400x1260).

## GitHub social preview

The repository's **Social preview** image (Settings → Social preview) cannot be set through the API or `gh`;
upload `zorvia-share-card.png` there by hand after it changes.

Licence wording follows `LICENSE` (Zyvor Production Licence v2.0). The version chip tracks `Cargo.toml` (currently 0.8.1) and the
CHANGELOG.

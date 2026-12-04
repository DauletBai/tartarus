# Qazna brand assets

The canonical red shanyrak is `qazna.svg`. On 3 December 2026 the author
selected the artwork from `qazaq-ai/adam` (`assets/readme-pulse.svg`, commit
`c6f4c3a38759d9f709416945c86278e211a0fda2`) for Qazna as well.
It preserves the six-stroke geometry, translucent red base, moving red channels
and 1.83-second pulse. The README and portal show only the travelling side pulse,
without stationary side lines or a surrounding circle. The red mark represents
continuous circulation of provision, not a medical service.

- `qazna.svg`: scalable animated master, with reduced-motion support.
- `readme-pulse.svg`: transparent README banner combining the canonical shanyrak and the portal heartbeat trace in one self-contained image. The smooth trace rises 46 units and falls 54 from its baseline. A 72-unit opaque segment leads a 72-unit fading tail. The README selects the motionless companion `readme-pulse-still.svg` when the system requests reduced motion.
- `favicon.svg`: static, solid, transparent favicon derived from the same lines.
- `favicon.ico`: woven 16/32/48-pixel PNG entries for browser compatibility.
- `favicon-32.png`, `apple-touch-icon.png`, `icon-192.png`, `icon-512.png`: woven raster derivatives.

At the author's request, the raster variants alternate over/under at neighbouring
crossings. A soft contact shadow and restrained cylindrical highlight distinguish
the channels even where two bright lines cross. Their transparent background,
canonical geometry are preserved; the channels use the animated mark’s red. The animated
`qazna.svg` is the master; `favicon.svg` remains the flat static vector option.
- `badges/`: local README badges generated from Cargo metadata and declared project requirements.

Run `python3 scripts/brand_assets.py` to regenerate derivatives and badges using
only the Python standard library. No uploaded image, external image service,
web font or CDN is required. Source and derivatives must not be copied into
multiple application directories: reference this directory, or copy from it as a
build step. Animation support depends on the renderer; favicon assets are static.
These project graphics are provided under CC BY-SA 4.0, as project documentation.
The source brand remains the author's work; this does not confer trademark rights.

For a web build that serves this directory at `/brand/`:

```html
<link rel="icon" href="/brand/favicon.svg" type="image/svg+xml">
<link rel="icon" href="/brand/favicon.ico" sizes="16x16 32x32 48x48">
<link rel="apple-touch-icon" href="/brand/apple-touch-icon.png">
```

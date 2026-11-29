---
name: Cyber-Industrial Telemetry
colors:
  surface: '#101419'
  surface-dim: '#101419'
  surface-bright: '#36393f'
  surface-container-lowest: '#0a0e13'
  surface-container-low: '#181c21'
  surface-container: '#1c2025'
  surface-container-high: '#262a30'
  surface-container-highest: '#31353b'
  on-surface: '#e0e2ea'
  on-surface-variant: '#bac9cc'
  inverse-surface: '#e0e2ea'
  inverse-on-surface: '#2d3136'
  outline: '#849396'
  outline-variant: '#3b494c'
  surface-tint: '#00daf3'
  primary: '#c3f5ff'
  on-primary: '#00363d'
  primary-container: '#00e5ff'
  on-primary-container: '#00626e'
  inverse-primary: '#006875'
  secondary: '#ffb5a0'
  on-secondary: '#5f1500'
  secondary-container: '#d73b00'
  on-secondary-container: '#fffbff'
  tertiary: '#e8edf9'
  on-tertiary: '#2b3139'
  tertiary-container: '#cbd1dc'
  on-tertiary-container: '#545963'
  error: '#ffb4ab'
  on-error: '#690005'
  error-container: '#93000a'
  on-error-container: '#ffdad6'
  primary-fixed: '#9cf0ff'
  primary-fixed-dim: '#00daf3'
  on-primary-fixed: '#001f24'
  on-primary-fixed-variant: '#004f58'
  secondary-fixed: '#ffdbd1'
  secondary-fixed-dim: '#ffb5a0'
  on-secondary-fixed: '#3b0900'
  on-secondary-fixed-variant: '#862200'
  tertiary-fixed: '#dde3ee'
  tertiary-fixed-dim: '#c1c7d2'
  on-tertiary-fixed: '#161c24'
  on-tertiary-fixed-variant: '#414750'
  background: '#101419'
  on-background: '#e0e2ea'
  surface-variant: '#31353b'
typography:
  headline-xl:
    fontFamily: Hanken Grotesk
    fontSize: 40px
    fontWeight: '700'
    lineHeight: 48px
    letterSpacing: -0.02em
  headline-xl-mobile:
    fontFamily: Hanken Grotesk
    fontSize: 30px
    fontWeight: '700'
    lineHeight: 38px
    letterSpacing: -0.02em
  headline-lg:
    fontFamily: Hanken Grotesk
    fontSize: 32px
    fontWeight: '600'
    lineHeight: 40px
    letterSpacing: -0.015em
  headline-lg-mobile:
    fontFamily: Hanken Grotesk
    fontSize: 24px
    fontWeight: '600'
    lineHeight: 32px
    letterSpacing: -0.01em
  headline-md:
    fontFamily: Hanken Grotesk
    fontSize: 22px
    fontWeight: '600'
    lineHeight: 28px
    letterSpacing: -0.01em
  headline-sm:
    fontFamily: Hanken Grotesk
    fontSize: 18px
    fontWeight: '600'
    lineHeight: 24px
  title-md:
    fontFamily: Hanken Grotesk
    fontSize: 16px
    fontWeight: '600'
    lineHeight: 22px
  body-lg:
    fontFamily: Space Mono
    fontSize: 15px
    fontWeight: '400'
    lineHeight: 24px
  body-md:
    fontFamily: Space Mono
    fontSize: 13px
    fontWeight: '400'
    lineHeight: 20px
  body-sm:
    fontFamily: Space Mono
    fontSize: 11px
    fontWeight: '400'
    lineHeight: 16px
  label-lg:
    fontFamily: Space Mono
    fontSize: 12px
    fontWeight: '700'
    lineHeight: 16px
    letterSpacing: 0.05em
  label-md:
    fontFamily: Space Mono
    fontSize: 11px
    fontWeight: '500'
    lineHeight: 14px
    letterSpacing: 0.08em
  label-sm:
    fontFamily: Space Mono
    fontSize: 9px
    fontWeight: '700'
    lineHeight: 12px
    letterSpacing: 0.12em
rounded:
  sm: 0.25rem
  DEFAULT: 0.5rem
  md: 0.75rem
  lg: 1rem
  xl: 1.5rem
  full: 9999px
spacing:
  gutter: 1rem
  gutter-desktop: 1.5rem
  margin: 1rem
  margin-desktop: 2rem
  space-xs: 0.25rem
  space-sm: 0.5rem
  space-md: 1rem
  space-lg: 1.5rem
  space-xl: 2.5rem
---

## Brand & Style

This design system establishes a high-performance telemetry cockpit interface for low-level systems tuning and runtime optimization. It draws from a cyber-industrial aesthetic: utilitarian, ruthlessly functional, yet elevated with precision typography, calibrated light-emission glows, and high-density metric visualization. 

The visual identity targets systems engineers, performance enthusiasts, and developers who demand zero-latency feedback, clear hierarchy under cognitive load, and immediate situational awareness. The emotional response is focused, surgical, and authoritative—bridging the gap between raw hardware metrics and high-end software control.

### Visual Style
- **Cyber-Industrial Minimalism & Glass Telemetry:** Jet obsidian foundations paired with semi-translucent dark slate modules, sub-pixel border framing, and razor-sharp high-contrast electric cyan highlights.
- **Instrument-Grade Contrast:** Deep obsidian backgrounds act as absolute non-reflective voids, allowing glowing cyan telemetry traces, orange status indicators, and tactical metrics to communicate state transitions instantaneously without visual clutter.

## Colors

The color palette is engineered specifically for deep dark mode, prioritizing high legibility for rapid diagnostic scanning:

- **Primary (`#00E5FF` - Electric Cyan):** The primary signal carrier. Used for real-time telemetry nodes, active sparklines, focus rings, interactive toggles in the engaged state, and critical metrics.
- **Secondary (`#FF5722` - Oxide Orange):** Reserved for execution actions, hardware write cycles, aggressive kernel overrides, and high-impact parameter changes.
- **Tertiary (`#121820` - Obsidian Surface):** Mid-tier surface container color that establishes structural boundaries against the deep background canvas.
- **Neutral Canvas (`#0B0F14` - Void Slate):** The primary non-reflective background canvas providing infinite depth and zero eye strain in dark environments.
- **Status Accents:**
  - **Success Emerald (`#00E676`):** Thermal stability, zero-jitter state, verified thread lock.
  - **Warning Amber (`#FFB300`):** Core throttling, voltage variance, threshold near-limit warnings.
  - **Neutral High-Contrast Slate (`#E0E6ED` and `#94A3B8`):** Strict, readable typography tiers ensuring WCAG AAA legibility against black surfaces.

## Typography

The typographic hierarchy pairs the surgical, contemporary precision of **Hanken Grotesk** with the strict, fixed-width discipline of **Space Mono**:

- **Headlines (`Hanken Grotesk`):** Used strictly for high-level module identification, category anchors, and telemetry panel titles. Tight tracking and deliberate weights convey structural authority without visual distortion.
- **Body & Metrics (`Space Mono`):** Every numerical readout, clock rate, microsecond latency counter, hex address, and instruction pipeline metric is rendered in Space Mono. The monospaced cadence prevents layout shifts during rapid numeric fluctuations (e.g., dynamic core frequency rendering).
- **Labels & Badges (`Space Mono` uppercase):** Telemetry status chips, state tags, and pinout markers employ spaced uppercase monospaced text to simulate avionics or industrial instrumentation panels.

## Layout & Spacing

The layout model is built on an adaptive fluid grid optimized for high-density information display:

- **Desktop (1024px+):** 12-column dynamic grid with a `margin-desktop` of 2rem and `gutter-desktop` of 1.5rem. Content forms modular cockpit pods spanning 3, 4, 6, or 12 columns.
- **Tablet (768px - 1023px):** 8-column layout. Multi-core performance plots consolidate into dual-column layouts; secondary hardware graphs collapse into tabbed panels.
- **Mobile (< 768px):** 4-column layout with 1rem margins. Cards reflow into vertical, touch-friendly metric strips with full horizontal swipe support for real-time graphs.
- **Rhythm:** Spacing follows an absolute 4px/8px modular base. `space-xs` (4px) isolates micro-data chips; `space-sm` (8px) separates key-value metric pairs; `space-md` (16px) establishes internal component padding; `space-lg` and `space-xl` define structural module separations.

## Elevation & Depth

Visual hierarchy does not rely on traditional muddy drop shadows; it uses calibrated **tonal layering**, **sub-pixel boundary framing**, and **photonic glow fields**:

1. **Surface 0 (Canvas Base):** Deep non-reflective slate `#0B0F14`.
2. **Surface 1 (Modules / Panels):** Elevated `#121820` with a 1px continuous hairline stroke of `rgba(255, 255, 255, 0.07)`.
3. **Surface 2 (Active Widgets / Inspect Trays):** `#1A222D` with edge-lit accents (`rgba(0, 229, 255, 0.25)`).
4. **Photonic Telemetry Bloom:** Active indicator lights, switches, and critical warning nodes cast tight, saturated inner/outer blurs:
   - *Cyan Glow:* `0 0 12px rgba(0, 229, 255, 0.35)`
   - *Oxide Glow:* `0 0 12px rgba(255, 87, 34, 0.4)`
5. **Backdrop Blurs:** Floating contextual menus and hardware inspector drawers utilize `backdrop-filter: blur(12px)` over a 75% alpha fill of `#0B0F14`.

## Shapes

The design system implements a controlled **Level 2 (Rounded)** shape rhythm:
- Base interface nodes, buttons, input fields, and metric tiles take a balanced `0.5rem` (8px) corner radius.
- Larger telemetry cards, chart containers, and modal dialogs scale to `rounded-lg` (`1rem` / 16px).
- Rugged badges, system tags, and micro pill status dots use fully pill-shaped contours (`rounded-full`) to contrast against the sharp internal geometry of monospaced telemetry data.

### Motion & Feedback
- Kurva utama `cubic-bezier(0.2, 0.8, 0.2, 1)` (decelerate) untuk transisi background/border 160–180ms.
- Kurva aksen overshoot `cubic-bezier(0.34, 1.56, 0.64, 1)` khusus knob switch (220ms) & indikator tab (260ms) — memberi rasa "klik" mekanis.
- Hover kartu: halo cyan 5% dengan fade 200ms (tanpa pergeseran layout). Tombol: pressed `opacity 0.85`, disabled `0.55`, transisi 90ms.

## Components

### Buttons
- **Primary Telemetry Action:** Electric cyan outline with subtle cyan gradient wash (`rgba(0, 229, 255, 0.12)`), text in `#00E5FF`, font `Space Mono` bold. On hover, fills with solid `#00E5FF` and black text (`#0B0F14`) paired with an external cyan bloom.
- **Oxide Execution Action:** High-intensity primary button for flashing changes, writing to NVRAM, or kernel commit. Solid `#FF5722` fill with white text, casting a warm ambient glow on hover.
- **Subtle / Ghost:** Dark slate background `#121820`, 1px border `rgba(255, 255, 255, 0.1)`, neutral slate text.

### Tactile Toggle Switches
- Track dimension: 44px × 24px. Built with a recessed `#0B0F14` background and a 1px border.
- Knob: 18px circle, `#94A3B8` when disabled. When active, slides right, snaps to `#00E5FF`, and emits an 8px cyan back-glow with an instant mechanical transition curve (`cubic-bezier(0.2, 0.8, 0.2, 1)`).

### Input Fields & Parameter Steppers
- Background: `#0E141B`, framed by a 1px border in `#1E2836`.
- Typography: `Space Mono` 13px with instant cursor response.
- Focus: Border illuminates to `#00E5FF` with a zero-delay 3px semi-transparent ring. Stepper increment/decrement buttons feature tactile click states with immediate numerical rolling animation.

### Metric Cards & Telemetry Containers
- Enclosure: `#121820` with a 1px hairline border (`rgba(255, 255, 255, 0.08)`).
- Header: Contains an uppercase `Space Mono` category badge, live pulse indicator dot, and numerical frequency counter.
- Chart Surface: Darkened inset grid (`#0B0F14`) featuring vector telemetry sparklines rendered in `#00E5FF` with glowing area fill gradients underneath.

### Chips & Telemetry Badges
- Micro-pill badges with 1px border framing:
  - *Stable:* Emerald text `#00E676`, border `rgba(0, 230, 118, 0.3)`, fill `rgba(0, 230, 118, 0.06)`.
  - *Telemetry Active:* Cyan text `#00E5FF`, border `rgba(0, 229, 255, 0.3)`, fill `rgba(0, 229, 255, 0.06)`.
  - *Warning:* Amber text `#FFB300`, border `rgba(255, 179, 0, 0.3)`, fill `rgba(255, 179, 0, 0.06)`.

### Checkboxes & Radio Selectors
- Rigid 16px geometric squares/circles. Unchecked: 1px border `#334155` on `#0B0F14`. Checked: `#00E5FF` fill with a pure black checkmark glyph and peripheral light bloom.
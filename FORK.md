# Fork provenance

- Upstream: https://github.com/hecrj/cosmic-text
- Base: `6adc2364289fd241daed751948a03d0aea5a31ca`
- Branch: `enzim`; crate names and upstream ancestry are unchanged.
- License: MIT OR Apache-2.0. Upstream license files and notices are retained.

## Changes

- Retain prepared editor layouts and bound cache, drag, and highlight work.
- Align text, carets, and decorations with shaped geometry.
- Support exclusion rectangles, bidirectional intrinsic widths, and wrapped ellipses.
- Use desktop rendering preferences, emoji presentation, and family-aware font fallback.
- Cache shaped runs, font discovery results, and matched faces' variable weight ranges.

Git LFS retains the original test fonts and images.

Unicode property data retains `LICENSE-Unicode`; font fixtures retain their
upstream OFL notices.

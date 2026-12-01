# ADR 0002: High-DPI Formula Region Rasterization Over Heuristic LaTeX Guessing

- **Status**: Accepted (2026-09-06)
- **Context**: Academic and technical PDFs encode mathematical equations using positioned symbol glyphs, custom TeX fonts, vector fraction rules, and radical paths without semantic MathML/LaTeX source. Heuristic symbol-to-LaTeX reconstruction frequently misreads subscripts, matrices, piecewise Chinese conditions, and multi-deck fractions—silently corrupting technical meaning.
- **Decision**: Detect inline and display formula bounding regions structurally (keeping ordinary numbered lists, units like `320 m²/g`, and code tokens in selectable prose), and rasterize verified formula regions directly from vector PDF instructions at configurable high pixel density (`mathPixelRatio = 3` at `28px` reading scale, clamped within `maxMathPixels`) with bundled offline CJK fallback.
- **Consequences**:
  - **Positive**: Guarantees visual fidelity for matrices, nested fractions, integrals, and mixed CJK piecewise equations across `18px–28px` reading sizes and `320px–1100px` viewports with local horizontal scrolling; zero hallucinated equations.
  - **Negative / Trade-offs**: Formula regions are embedded as crisp PNGs rather than selectable MathML/LaTeX tokens; downstream pipelines needing symbolic LaTeX require a dedicated VLM/OCR stage on those isolated formula crops.

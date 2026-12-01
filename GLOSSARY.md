# GLOSSARY.md — Unweft Domain Language

Ubiquitous language used across Rust modules (`crates/unweft`), Worker bindings (`web/`), tests, and ADRs. Use these exact terms in code identifiers, commit messages, and documentation.

| Term | Definition | Avoid |
| --- | --- | --- |
| **Source PDF** | Immutable caller-owned `Uint8Array` / `&[u8]` input document passed into conversion. Caller retains buffer ownership even across Worker cancellation. | raw file, template |
| **Glyph Evidence** | Extracted character record retaining raw character code, Unicode resolution source (`ToUnicode`, CMap, font encoding, or unmapped outline), baseline, advance width, style, and PDF object ID. | raw text, char string |
| **Glyph Outline Fallback** | Inline `<svg class="pdf-glyph">` emitted from embedded CFF/TrueType/Type1 outlines when a symbolic or custom-encoded font provides no valid Unicode mapping. | garbled char, guessed char |
| **Geometric Region** | Page-level spatial partition (single column, multi-column band, spanning header/figure, or rotated margin) inferred before line and paragraph assembly. | block, box |
| **Paragraph Continuation** | Merging of a paragraph split across column or physical page boundaries when font metrics, indentation, punctuation, and intervening-element invariants hold. | text concat, line join |
| **Running Folio / Margin** | Repeated header, footer, journal issue line, or sequential Arabic/Roman page number isolated into reversible `<aside>` metadata rather than deleted from output. | noise, stripped header |
| **Table Topology** | Reconstructed row/column grid (`rowspan`/`colspan` and shared open-table headers) derived from vector rule segments and aligned cell bounds. | text table, ASCII table |
| **Formula Region** | Display or complex inline mathematical expression isolated from surrounding prose and rasterized at configurable high pixel density (`mathPixelRatio`, default `3x` at `28px` body scale). | OCR formula, guessed LaTeX |
| **Reflowable Reading Document** | Self-contained HTML output with embedded CSS and lossless channel-reduced PNG data URLs that adapts cleanly across desktop and mobile viewports and supports idempotent `formatHtml` restyling without re-parsing the PDF. | static page clone, PDF viewer |
| **ResourceLimits** | Explicit, unified byte and pixel budget contract shared across Rust API, CLI, WASM `convertPdf`, and `formatHtml`. | magic cap, hard page limit |

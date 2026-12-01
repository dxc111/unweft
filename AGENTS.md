# AGENTS.md — Unweft Engineering Charter

Applies to the entire repository. `CLAUDE.md` provides a concise entrypoint for Claude Code; this document defines module boundaries, invariants, and verification standards for all coding agents and contributors.

## 1. System Overview

Unweft reconstructs fixed-layout PDF documents into self-contained, reflowable HTML documents locally—either in a browser `Worker` via WebAssembly or natively via CLI/Rust API—without uploading user files to any server.

| Path | Role | Boundary Rules |
| --- | --- | --- |
| `crates/unweft/` | Active pure-Rust core (`rlib` + `cdylib` + `unweft` CLI) | Zero C/C++ FFI; must compile cleanly on both host targets and `wasm32-unknown-unknown` |
| `web/pure-converter.js`, `web/pure-worker.js`, `web/pure-converter.d.ts` | Browser Worker SDK for the pure-Rust WASM build |Owns Worker lifecycle, cancellation (`AbortSignal`), and progress callbacks only; no PDF/HTML layout logic |
| `web/playground.{html,js,css}` | Zero-dependency side-by-side PDF vs. reflowed HTML workspace | Consumes public `pure-converter.js` interface |
| `scripts/` | Deterministic fixture generator, WASM packager, and corpus audit gates | Never print raw user PDF prose in logs |
| `src/`, `Cargo.toml` (root) | Retained legacy PDFium prototype (`unweft-pdfium`) | Frozen baseline for historical comparison; new work targets `crates/unweft` |

## 2. Module Ownership (`crates/unweft/src/`)

- **Ingestion & Safety (`file_boundary.rs`, `pdf_io.rs`, `limits.rs`, `budgets.rs`, `normalize.rs`)**: In-memory PDF normalization, stream decompression guards (`MAX_STREAM`), recursion bounds, and shared `ResourceLimits`.
- **Fonts & Glyph Evidence (`fonts.rs`, `font_cmap.rs`, `font_widths.rs`, `font_program.rs`, `font_outlines.rs`, `glyph_outline.rs`, `ocr_text.rs`)**: `ToUnicode` CMap precedence, Adobe CID collections, vertical `DW2`/`W2` metrics, embedded Type1/CFF/TrueType outline extraction, and hidden OCR layer handling.
- **Content Stream Extraction (`state.rs`, `operations.rs`, `extract.rs`, `text.rs`, `graphics.rs`, `path.rs`)**: PDF graphics/text state machine, CTM transforms, clipped vector segments, and source provenance IDs.
- **Layout & Structure Reconstruction (`lines.rs`, `regions.rs`, `reading_order.rs`, `paragraphs.rs`, `headings.rs`, `structure.rs`, `document_layout.rs`)**: Column gutter detection, tagged structure tree verification, CJK/Latin cross-column and cross-page paragraph continuation, running folio/header isolation, and conservative hyphen recovery.
- **Tables, Figures & Math (`tables.rs`, `table_grid.rs`, `table_rules.rs`, `figures.rs`, `captions.rs`, `math.rs`, `math_inline.rs`, `math_display.rs`, `render_math.rs`)**: Vector-edge grid & open-ruled table topology (`rowspan`/`colspan`), bidirectional bilingual figure-caption binding, and 3x high-DPI equation rasterization with offline CJK fallback.
- **Rendering & Serialization (`render.rs`, `render_region.rs`, `png.rs`, `html.rs`, `reading.rs`, `reading.css`, `wasm.rs`)**: Page-scoped CPU rasterization, lossless PNG channel reduction, self-contained HTML serialization, and idempotent `formatHtml` reading-style updates.

## 3. Non-Negotiable Engineering Invariants

1. **Source Provenance & No Silent Guessing**:
   - Follow strict character resolution order: `ActualText` (retaining glyph evidence) → `ToUnicode` → Predefined/Embedded CMap → Embedded Font Program / Differences → Original SVG Glyph Outline (`pdf-glyph`) + diagnostic.
   - Never treat `Identity-H` / `Identity-V` raw CIDs as Unicode code points, and never use dictionary heuristics to "fix" broken upstream OCR/ToUnicode tables.
2. **Conservative Continuation & Structure**:
   - Use PDF structure tags (`MCID`) for reading order only when they unambiguously cover page content; emit an explicit diagnostic when falling back on hybrid/malformed pages.
   - Cross-page and cross-column paragraph continuation must respect blank pages, figure/heading barriers, list/reference markers, and CJK vs. Latin punctuation rules. Line-end de-hyphenation requires witnessing the unhyphenated token elsewhere in the same document.
3. **Explicit Resource Quotas**:
   - Both `convert` and `format_html` enforce `ResourceLimits` (default: `128 MiB` input, `256 MiB` total PNG, `512 MiB` HTML, `16 MP` per formula, `32 MP` per image, `64 MP` per page). Exceeding a quota returns a typed error and never truncates pages silently.
4. **Native ↔ WASM Determinism**:
   - Given identical bytes and `ResourceLimits`, native Rust and `wasm32-unknown-unknown` must produce identical HTML DOM structure and text content.

## 4. Development & Verification Workflow

- **Vertical-Slice TDD**: Reproduce layout, font, table, or math edge cases first with a synthetic PDF test in `crates/unweft/tests/{extraction,font_programs,layout_relations,math,reading,rendering,semantics,capacity}.rs`, observe failure, then implement the minimal root-cause fix.
- **Keep Steps Small**: Keep commits focused on a single concern (layout rule, font decoding, rendering optimization, or documentation) following Conventional Commits (`feat:`, `fix:`, `refactor:`, `perf:`, `test:`, `docs:`, `ci:`, `chore:`).
- **Required Pre-Commit Gates**:
  1. `cargo test --manifest-path crates/unweft/Cargo.toml --locked`
  2. `cargo clippy --manifest-path crates/unweft/Cargo.toml --locked --all-targets -- -D warnings`
  3. `cargo check --manifest-path crates/unweft/Cargo.toml --target wasm32-unknown-unknown --locked`

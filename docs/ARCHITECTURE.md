# Unweft Architecture

Unweft transforms fixed-page PDF files into self-contained, reflowable HTML documents locally—running the exact same pure-Rust engine natively (`unweft` CLI / Rust crate) and inside a browser `Web Worker` (`wasm32-unknown-unknown`).

## 1. End-to-End Conversion Pipeline

```mermaid
flowchart LR
  A[PDF Bytes] --> B[PDF I/O & Limits]
  B --> C[Font, CMap & Outline Decoder]
  C --> D[State Machine: Glyphs & Vector Paths]
  D --> E[Regions, Tables & Math Classifier]
  E --> F[Reading Order & Continuation]
  F --> G[Page-Scoped CPU Rasterizer]
  G --> H[Self-Contained Reflowable HTML]
  H --> I[Idempotent formatHtml Restyler]
```

## 2. Layered Module Map (`crates/unweft/src/`)

| Stage | Modules | Key Responsibilities |
| --- | --- | --- |
| **1. Boundary & Quotas** | `file_boundary.rs`, `pdf_io.rs`, `normalize.rs`, `limits.rs`, `budgets.rs` | Repairs producer tail/xref quirks in memory, guards stream decompression (`MAX_STREAM`), and enforces `ResourceLimits` across conversion and reformatting. |
| **2. Typography & Evidence** | `fonts.rs`, `font_cmap.rs`, `font_widths.rs`, `font_program.rs`, `font_outlines.rs`, `glyph_outline.rs`, `ocr_text.rs` | Resolves `ToUnicode`, embedded/predefined Adobe CMaps, vertical `DW2`/`W2` metrics, Type1/CFF/TrueType glyph programs, and SVG `<path>` outline fallbacks for unmapped symbolic fonts. |
| **3. Content Extraction** | `state.rs`, `operations.rs`, `extract.rs`, `text.rs`, `graphics.rs`, `path.rs` | Executes PDF content streams and Form XObjects, tracks CTM transforms and clip intersections, and records object-level provenance on every glyph and segment. |
| **4. Spatial & Semantic Layout** | `lines.rs`, `regions.rs`, `tables.rs`, `table_grid.rs`, `table_rules.rs`, `figures.rs`, `captions.rs`, `math*.rs` | Splits multi-column bands around spanning figures, reconstructs ruled and open-header tables (`rowspan`/`colspan`), binds bilingual captions, and isolates inline/display math regions. |
| **5. Document Flow** | `structure.rs`, `reading_order.rs`, `paragraphs.rs`, `headings.rs`, `document_layout.rs` | Honors verified PDF structure trees (`MCID`), falls back to geometric column order with diagnostics, merges CJK/Latin cross-column & cross-page paragraphs, and isolates running folios. |
| **6. Rendering & Output** | `render.rs`, `render_region.rs`, `render_math.rs`, `png.rs`, `html.rs`, `reading.rs`, `wasm.rs` | Renders figures and `3x` high-DPI formulas page-by-page (releasing caches per page), strips redundant RGBA/RGB channels losslessly, and emits standalone HTML with reversible `formatHtml` metadata. |

## 3. Native & Browser Worker Execution Model

- **Zero Data Egress**: In browser and desktop WebView hosts (Web, Electron, Tauri, Capacitor), `web/pure-converter.js` spawns an isolated module `Worker` (`web/pure-worker.js`) per conversion and terminates it on completion, error, or `AbortController.abort()`, immediately reclaiming the WASM linear memory heap.
- **Caller Buffer Ownership**: Input `Uint8Array` bytes remain owned by the caller rather than detached, so retries or fallback workflows after cancellation require zero re-reading.
- **Native ↔ WASM Parity**: `crates/unweft` contains zero C/C++ FFI or platform-dependent font lookups. Across the 34-document (1,942-page) validation corpus, native CLI and headless Chromium WASM produced **34/34 identical HTML DOM & text structures** (28 byte-identical files; minor sub-pixel channel deltas ≤ `3/255` on 6 files).

## 4. Resource Quotas (`ResourceLimits`)

Unweft replaces arbitrary page-count caps with explicit byte and pixel quotas shared across Rust, WASM, and CLI:

| Quota Field | Default Value | Purpose |
| --- | --- | --- |
| `maxInputBytes` | `128 MiB` | Guards initial PDF buffer ingestion |
| `maxTotalPngBytes` | `256 MiB` | Bounds cumulative embedded PNG payload |
| `maxHtmlBytes` | `512 MiB` | Bounds serialized standalone HTML size |
| `maxMathPixels` | `16,000,000` (`16 MP`) | Bounds individual high-DPI formula rasterization |
| `maxImagePixels` | `32,000,000` (`32 MP`) | Bounds single figure/soft-mask decode & render |
| `maxPageImagePixels` | `64,000,000` (`64 MP`) | Bounds cumulative rasterized pixels on one page |

When any budget is exceeded, Unweft returns a deterministic error rather than silently dropping pages or degrading resolution. Callers processing ultra-high-DPI scanned books (e.g., 700+ pages with `7005×9900` soft masks) can raise `limits` explicitly per invocation.

# Unweft

[![CI](https://github.com/dxc111/unweft/actions/workflows/ci.yml/badge.svg)](https://github.com/dxc111/unweft/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](./LICENSE)
[![Rust](https://img.shields.io/badge/Rust-2024_Edition-dea584?logo=rust)](./crates/unweft/Cargo.toml)
[![WebAssembly](https://img.shields.io/badge/Target-WebAssembly_%2B_Native_CLI-654ff0?logo=webassembly)](./docs/ARCHITECTURE.md)

**English** | [简体中文](./README.zh-CN.md)

> **Unweave fixed pages back into living, reflowable document structure.**

**Unweft** is a local-first PDF-to-reflowable-HTML structural parser built in **100% safe Rust** and compiled to a **single WebAssembly module** (`wasm32-unknown-unknown`). It reconstructs reading order, multi-column CJK/Latin prose continuations, vector-ruled & open tables, figure-caption bindings, and high-DPI mathematical equations directly inside a browser `Web Worker` or native Rust CLI—with **zero server uploads** and **zero C/C++ PDFium runtime dependencies**.

Designed as the ingestion counterpart to [**Pageweft**](https://github.com/dxc111/page-weft) (HTML/CSS pagination & PDF typesetting engine), Unweft serves both **human-centric reflowable reading** across desktop/mobile WebViews and **structure-aware RAG / Agentic Document Processing**.

---

## Why Unweft?

Fixed-layout PDFs discard semantic flow: two-column papers interleave across columns, CJK paragraphs shatter at line wraps, symbolic CFF fonts lose Unicode mappings, and borderless academic tables collapse into flat text.

Unweft solves these at the PDF stream and geometry layer without cloud APIs:

- **Pure-Rust Single-WASM Engine**: Built on `lopdf`, `skrifa`, `read-fonts`, and `hayro` (`crates/unweft`). Runs identically in native Rust (`unweft` CLI / library) and browser Workers with no C++ bridge or `SharedArrayBuffer`/COOP/COEP headers required.
- **Evidence-First Typography & Font Decoding**: Resolves `ActualText` → `ToUnicode` → Adobe CMaps (`hayro-cmap`) → vertical `DW2`/`W2` CID metrics → embedded Type1/CFF/TrueType outlines. When a symbolic font lacks valid Unicode, Unweft emits exact inline SVG `<path class="pdf-glyph">` outlines rather than silently corrupting or guessing text.
- **Structure-Aware Reading Flow**: Honors verified PDF structure trees (`MCID`) when complete, falls back to geometric gutter/column partitioning, merges cross-column and cross-page CJK/Latin paragraphs conservatively, recovers document-verified line-end hyphens, and isolates sequential running headers/folios into reversible `<aside>` blocks.
- **Vector-Edge Table & Bilingual Caption Recovery**: Reconstructs grid and open-ruled academic tables (`rowspan`/`colspan` and shared partial-rule headers) from clipped vector segments, and binds multi-panel figures with single or bilingual (`Figure` / `图`) captions.
- **3x High-DPI Equation Isolation**: Detects display and complex inline formulas while keeping units (`320 m²/g`) and numbered items in selectable prose, rasterizing equation regions at `3x` pixel density (`28px` reading scale) with bundled offline CJK fallback.
- **Explicit Fail-Fast Resource Quotas**: Unified `ResourceLimits` (`128 MiB` input, `256 MiB` PNG, `512 MiB` HTML, pixel guards per formula/image/page) prevent runaway memory growth without arbitrary 200-page caps or silent page dropping.

---

## Architecture

```mermaid
flowchart LR
  A[Caller PDF Bytes] --> B[PDF I/O & ResourceLimits]
  B --> C[Font, CMap & Outline Decoder]
  C --> D[Content Stream State Machine]
  D --> E[Columns, Tables, Figures & Math]
  E --> F[Reading Order & Continuation]
  F --> G[Page-Scoped CPU Rasterizer]
  G --> H[Standalone Reflowable HTML]
  H --> I[Idempotent formatHtml Restyler]
```

See [`docs/ARCHITECTURE.md`](./docs/ARCHITECTURE.md) for the full module ownership map and [`docs/adr/`](./docs/adr/) for key architectural decisions.

---

## Validation & Engineering Evidence

All numbers below are reproducible from the repository test suites and documented validation gates (see [`docs/ordered-fixes.md`](./docs/ordered-fixes.md)):

| Dimension | Verified Result |
| --- | --- |
| **Pure-Rust Test Gates** | **82 / 82** unit & integration tests passing across 8 suites (`extraction`, `font_programs`, `layout_relations`, `semantics`, `math`, `reading`, `rendering`, `capacity`) + zero `clippy -D warnings` |
| **Real-World Corpus Parity** | **34 PDFs / 1,942 pages** (2-page clinical reports to 704-page scanned textbooks): **34 / 34** native Rust ↔ Chrome WASM structural & text parity (**28** byte-identical HTML outputs) |
| **Embedded Visual Integrity** | **2,939 / 2,939** generated PNGs decoded in Chromium with **0** all-white/blank regressions and lossless RGBA→RGB/L8 channel reduction |
| **Responsive Viewport Matrix** | **48 / 48** viewport checks passing (`8` representative complex pages × `18px/28px` reading sizes × `320px/390px/1100px` widths) with `≥ 3x` formula pixel density |
| **Worker Lifecycle & Ownership** | Per-run isolated `Worker` termination frees WASM linear heap immediately on success, error, or `AbortSignal`; caller `Uint8Array` buffer is never detached |

---

## Quick Start

### Prerequisites

- **Rust** `1.93+` with `wasm32-unknown-unknown` target (`rustup target add wasm32-unknown-unknown`)
- **wasm-pack** (for building the browser WASM bundle)
- **Node.js** `22+` (for the local dev server and packaging scripts; zero runtime npm dependencies)

### Run Tests & Interactive Playground

```bash
# Run the 82 pure-Rust unit and integration tests
npm test

# Build the pure-Rust WASM package into web/pure-pkg/ and start the local server
npm run build
npm run dev
```

Open **[`http://127.0.0.1:4173/playground.html`](http://127.0.0.1:4173/playground.html)** to launch the dual-pane **Unweft Playground**:
- Compare original PDFs side-by-side against reflowed HTML with 4 built-in synthetic fixtures or drag-and-drop local files.
- Adjust font size, caption scale, line height, and running header/folio visibility live without re-parsing the PDF.
- Inspect structural diagnostics, view clean standalone HTML source, or download offline-ready `.html` files.

---

## Usage

### 1. Browser / WebView Worker SDK (`JavaScript / TypeScript`)

Distribute `pure-converter.js`, `pure-worker.js`, `pure-converter.d.ts`, and `pure-pkg/` together on the same local origin:

```ts
import { convertPdf, formatHtml } from './pure-converter.js';

const controller = new AbortController();

const result = await convertPdf(new Uint8Array(await file.arrayBuffer()), {
  password: '',
  mathPixelRatio: 3,
  signal: controller.signal,
  onProgress: ({ stage, page, total }) => {
    console.log(`[${stage}] ${page}/${total}`);
  },
});

// result.html is a standalone, offline-capable HTML document with embedded CSS & PNGs.
console.log(result.pages, result.paragraphs, result.images, result.diagnostics);

// Restyle an already-converted HTML document idempotently without re-converting the PDF:
const restyledHtml = await formatHtml(result.html, {
  fontSize: 20,
  captionFontSize: 15,
  lineHeight: 1.8,
  hideRunning: true,
});
```

Full TypeScript contracts (including `ResourceLimits` overrides) are declared in [`web/pure-converter.d.ts`](./web/pure-converter.d.ts).

### 2. Native Rust CLI

```bash
# Convert a local PDF to standalone reflowable HTML
cargo run --manifest-path crates/unweft/Cargo.toml --release -- input.pdf output.html

# Optionally pass explicit JSON resource quotas as the third argument
cargo run --manifest-path crates/unweft/Cargo.toml --release -- input.pdf output.html limits.json
```

### 3. Standalone Distributable Bundle

After `npm run build`, package a distributable archive containing the Worker entrypoints, WASM binary, `THIRD_PARTY_NOTICES.txt`, and SHA-256 manifest:

```bash
python3 scripts/package-rust.py
# Output: output/unweft/unweft-wasm.zip
```

---

## Known Boundaries

Unweft reports diagnostics explicitly rather than masking limitations:

- **No Built-In OCR**: Image-only scanned pages without an embedded text layer are preserved as page visuals with a diagnostic warning.
- **Visual Formula Preservation**: Equations are rendered as crisp high-DPI PNGs (`3x`) rather than converted into LaTeX/MathML source (see [ADR 0002](./docs/adr/0002-high-dpi-formula-rasterization.md)).
- **Broken Source Encodings**: If a source PDF embeds corrupted `ToUnicode` or OCR text layers, Unweft preserves the source evidence and diagnostics without guessing words from context.

---

## Repository & AI-Native Engineering Map

This repository is structured for both human engineers and AI coding agents (Claude Code, Codex, Cursor):

```text
unweft/
├── CLAUDE.md                 # Concise Claude Code harness entrypoint & verification gates
├── AGENTS.md                 # Module boundaries, parsing invariants & TDD workflow
├── GLOSSARY.md               # Ubiquitous domain language (Glyph Evidence, ResourceLimits, etc.)
├── .claude/settings.json     # Scoped safe verification command permissions
├── crates/unweft/            # Active pure-Rust core (50 focused modules + 8 test suites)
├── web/                      # Zero-dependency Worker SDK & dual-pane browser Playground
├── scripts/                  # Deterministic PDF fixture builder, packager & audit gates
└── docs/                     # Architecture guide, ADRs, prior-art survey & corpus reports
```

 Start at [`docs/README.md`](./docs/README.md) for the complete documentation index.

---

## License

Released under the [MIT License](./LICENSE). Bundled font and third-party notices are documented in [`crates/unweft/data/NOTICE.md`](./crates/unweft/data/NOTICE.md) and [`THIRD_PARTY.md`](./THIRD_PARTY.md).

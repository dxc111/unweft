# Unweft Documentation Index

Start with [`ARCHITECTURE.md`](./ARCHITECTURE.md) for the end-to-end pure-Rust & WebAssembly pipeline, or jump directly to a topic below.

## Architecture & Decisions

- [`ARCHITECTURE.md`](./ARCHITECTURE.md) — End-to-end conversion pipeline, module responsibilities, native/WASM determinism, and `ResourceLimits` design.
- [`adr/0001-pure-rust-wasm-without-pdfium.md`](./adr/0001-pure-rust-wasm-without-pdfium.md) — ADR 0001: Migrating from dual-WASM PDFium C++ bindings to a single pure-Rust WebAssembly core.
- [`adr/0002-high-dpi-formula-rasterization.md`](./adr/0002-high-dpi-formula-rasterization.md) — ADR 0002: High-DPI (`3x`) equation region rasterization with offline CJK fallback over heuristic LaTeX guessing.

## Core Design & Algorithms

- [`pure-rust-plan.md`](./pure-rust-plan.md) — Dependency constraints, implementation phases, and acceptance criteria for the pure-Rust engine.
- [`reading-format.md`](./reading-format.md) — Reflowable reading format specification, idempotent `formatHtml` restyling, and cross-page continuation rules.
- [`math-layout.md`](./math-layout.md) & [`math-layout-research.md`](./math-layout-research.md) — Inline/display equation isolation, baseline alignment, and pixel-density scaling.
- [`layout-refactor.md`](./layout-refactor.md) & [`current-layout-review.md`](./current-layout-review.md) — Structure identity vs. reading index separation, table grid rules, and caption matching.
- [`pdf-to-html-open-source-survey.md`](./pdf-to-html-open-source-survey.md) & [`layout-prior-art-review.md`](./layout-prior-art-review.md) — Comparative source-level survey of existing open-source PDF parsers and layout engines.

## Corpus Validation & Acceptance Records

- [`ordered-fixes.md`](./ordered-fixes.md) — Final pure-Rust native + Chrome WASM validation across 34 real-world PDFs (1,942 pages, 2,939 PNGs, 82 unit/integration tests, 48 viewport checks).
- [`pure-rust-implementation.md`](./pure-rust-implementation.md) & [`pure-rust-fixes.md`](./pure-rust-fixes.md) — Initial pure-Rust migration and defect closure records.
- [`downloads-acceptance-2026-09-06.md`](./downloads-acceptance-2026-09-06.md), [`downloads-rust-acceptance.md`](./downloads-rust-acceptance.md), [`downloads-validation.md`](./downloads-validation.md), [`downloads-root-causes.md`](./downloads-root-causes.md) — Historical corpus audits and root-cause analyses.

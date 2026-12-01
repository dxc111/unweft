# CLAUDE.md — Unweft Quick Reference

Local-first PDF-to-reflowable-HTML structural parser written in pure Rust (`crates/unweft`) and compiled to a single WebAssembly module (`wasm32-unknown-unknown`) for zero-upload browser Worker and CLI execution.

For full architectural rules, module boundaries, and non-negotiable parsing invariants, read [`AGENTS.md`](./AGENTS.md). For ubiquitous domain terminology, read [`GLOSSARY.md`](./GLOSSARY.md).

## Verification Gates (Run Before Every Commit)

```bash
# 1. Pure-Rust unit & integration test suite (82 tests across 8 suites)
npm test

# 2. Strict lint gate (zero warnings across lib, bin, and tests)
cargo clippy --manifest-path crates/unweft/Cargo.toml --locked --all-targets -- -D warnings

# 3. WebAssembly target compilation check
cargo check --manifest-path crates/unweft/Cargo.toml --target wasm32-unknown-unknown --locked

# 4. Full WASM bundle build (requires wasm-pack)
npm run build
```

## Progressive-Disclosure Documentation Map

Read only the first document matching your task; follow links only when needed:

| Topic | Primary Entrypoint | Deeper Context |
| --- | --- | --- |
| Pipeline & module ownership | [`docs/ARCHITECTURE.md`](./docs/ARCHITECTURE.md) | [`docs/pure-rust-plan.md`](./docs/pure-rust-plan.md) |
| Domain vocabulary | [`GLOSSARY.md`](./GLOSSARY.md) | [`AGENTS.md`](./AGENTS.md) |
| Architectural decisions (Why pure Rust? Why 3x math PNG?) | [`docs/adr/0001-pure-rust-wasm-without-pdfium.md`](./docs/adr/0001-pure-rust-wasm-without-pdfium.md) | [`docs/adr/0002-high-dpi-formula-rasterization.md`](./docs/adr/0002-high-dpi-formula-rasterization.md) |
| Reading reflow & cross-page continuation | [`docs/reading-format.md`](./docs/reading-format.md) | [`crates/unweft/tests/semantics.rs`](./crates/unweft/tests/semantics.rs) |
| Math detection & rasterization | [`docs/math-layout.md`](./docs/math-layout.md) | [`crates/unweft/tests/math.rs`](./crates/unweft/tests/math.rs) |
| Resource budgets & corpus validation gates | [`docs/ordered-fixes.md`](./docs/ordered-fixes.md) | [`crates/unweft/tests/capacity.rs`](./crates/unweft/tests/capacity.rs) |

## Core Invariants

1. **Pure-Rust Core (`crates/unweft`)**: All parsing, layout reconstruction, table topology, math region isolation, and HTML serialization live in `crates/unweft`. Do not add C/C++ or PDFium dependencies to `crates/unweft`.
2. **Evidence Over Hallucination**: Never guess or invent Unicode characters when `ToUnicode`, predefined CMaps, or embedded glyph programs lack a mapping—preserve original glyph outlines (`<svg class="pdf-glyph">`) or explicit diagnostics.
3. **Fail-Fast Quotas (`ResourceLimits`)**: Enforce input, stream decompression, pixel, PNG, and HTML byte budgets explicitly. Never silently drop pages or downgrade output fidelity on quota overflow.
4. **Thin JS Host (`web/pure-*.js`)**: JavaScript owns only `Uint8Array` transfer, Worker lifecycle, `AbortSignal` cancellation, and progress events—zero layout heuristics in JS.

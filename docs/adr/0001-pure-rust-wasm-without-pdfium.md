# ADR 0001: Pure-Rust WebAssembly Core Without PDFium

- **Status**: Accepted (2026-09-05)
- **Context**: The initial prototype (`unweft-pdfium`) bridged a Rust layout crate to a prebuilt C++ PDFium WASM binary (`pdfium-lib 7902`). On a 34-document real-world PDF corpus, the dual-WASM architecture suffered from detached `ArrayBuffer` memory-view failures across linear heaps, opaque `PdfiumLibraryInternalError(FormatError)` crashes, loss of raw CMap/font-program provenance needed to distinguish bad `ToUnicode` tables from missing CFF outlines, and multi-runtime licensing/distribution friction.
- **Decision**: Implement the active engine (`crates/unweft`) in 100% safe Rust (`lopdf`, `hayro`, `hayro-cmap`, `read-fonts`, `skrifa`, `image`) compiled into a single `wasm32-unknown-unknown` module with zero C/C++ dependencies and no runtime fallback to PDFium.
- **Consequences**:
  - **Positive**: Single WASM heap eliminates cross-module `ArrayBuffer` detachment bugs; direct access to PDF streams, `ToUnicode`, `CIDToGIDMap`, and CFF/TrueType glyph outlines enables exact SVG outline fallback instead of character corruption; identical codebase runs in native CLI, Rust backends (RAG ingestion), and browser Workers.
  - **Negative / Trade-offs**: Pure-Rust CPU rasterization (`hayro`) must manage per-page memory carefully and bundle an offline CJK fallback font (`NotoSansCJKsc-Regular.otf`) for unembedded formula conditions, increasing the standalone WASM asset size (~16 MiB uncompressed font data).

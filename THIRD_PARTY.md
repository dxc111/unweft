# 第三方依赖说明

- [pdfium-render](https://github.com/ajrcarey/pdfium-render/tree/6cee8b9a3951832ac0ff62ce4c32800278001cb8)：许可证为 MIT OR Apache-2.0。Rust 桥接层通过源码提交和 Cargo.lock 固定版本。
- [PDFium](https://pdfium.googlesource.com/pdfium/)：采用 BSD 风格的项目许可证，第三方组件各自遵循独立许可证。请参阅上游[许可证](https://pdfium.googlesource.com/pdfium/+/refs/heads/main/LICENSE)，以及所选运行时的源码与构建来源。
- [pdfium-lib](https://github.com/paulocoutinhox/pdfium-lib)：本项目固定使用的 PDFium 7902 WASM 压缩包的构建与分发项目。其封装层许可证不能替代 PDFium 各组件的许可证。
- Rust 依赖的名称和版本记录在 Cargo.lock 中，各依赖自身的许可证继续适用。

该原型仅在本地使用，尚未发布。再次分发打包应用前，需要收集所选 PDFium 二进制和 Rust 依赖的完整声明。尚未代替用户选择应用级许可证。

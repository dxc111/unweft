生成的 JSON 文件包含编码、字形名称和 14 种标准字体的度量数据，
来源为 lopdf 0.44.0（MIT）和 hayro-interpret 0.7.0（MIT OR Apache-2.0）。
执行 `cargo fetch` 后，可通过 `python3 scripts/generate-rust-font-data.py` 重新生成。
许可证见同目录文件。这些数据表不包含操作系统字体。

`zapfdingbats.txt` 是 Adobe 提供的字形名称到 Unicode 的映射表，来源为
https://github.com/adobe-type-tools/agl-aglfn/blob/master/zapfdingbats.txt.
该文件保留了原始版权声明和再分发条款。

`NotoSansCJKsc-Regular.otf`：Noto Sans CJK SC，版本 2.004，未修改。
Copyright 2014–2021 Adobe，SIL Open Font License 1.1，见 `LICENSE-NOTO`。
来源：https://github.com/notofonts/noto-cjk/blob/main/Sans/OTF/SimplifiedChinese/NotoSansCJKsc-Regular.otf
SHA-256：`2c76254f6fc379fddfce0a7e84fb5385bb135d3e399294f6eeb6680d0365b74b`
该字体用于公式区域的离线栅格化回退，随 WASM 分发，不读取用户系统字体。

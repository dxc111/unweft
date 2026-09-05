生成的 JSON 文件包含编码、字形名称和 14 种标准字体的度量数据，
来源为 lopdf 0.44.0（MIT）和 hayro-interpret 0.7.0（MIT OR Apache-2.0）。
执行 `cargo fetch` 后，可通过 `python3 scripts/generate-rust-font-data.py` 重新生成。
许可证见同目录文件。这些数据表不包含操作系统字体。

`zapfdingbats.txt` 是 Adobe 提供的字形名称到 Unicode 的映射表，来源为
https://github.com/adobe-type-tools/agl-aglfn/blob/master/zapfdingbats.txt.
该文件保留了原始版权声明和再分发条款。

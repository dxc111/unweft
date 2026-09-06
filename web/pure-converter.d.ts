export interface Diagnostic { page: number | null; stage: string; code: string; message: string }
export interface ConversionResult {
  html: string; pages: number; paragraphs: number; images: number; warnings: string[];
  diagnostics: Diagnostic[];
  /** 完成时已分配的 WASM 线性内存，不是浏览器的峰值常驻内存（RSS）。 */
  wasmMemoryBytes: number;
}
export interface ConversionOptions {
  password?: string; signal?: AbortSignal;
  limits?: ResourceLimits;
  /** 公式在最大 28px 正文字号下的像素密度，1–6，默认 3。 */
  mathPixelRatio?: number;
  reading?: ReadingOptions;
  onProgress?: (progress: { page: number; total: number; stage: string }) => void;
}
/** 字节配额不代表实际峰值内存；null 表示不设页数/字形/图片数量配额。 */
export interface ResourceLimits {
  /** 默认 128 MiB。 */
  maxInputBytes?: number;
  /** 默认 256 MiB。 */
  maxPngBytes?: number;
  /** 默认 512 MiB。 */
  maxHtmlBytes?: number;
  /** 单公式像素预算，默认 1600 万。 */
  maxFormulaPixels?: number;
  /** 包括软蒙版，默认单图 3200 万像素；显式提高前需验证目标设备内存。 */
  maxDecodedImagePixels?: number;
  /** 默认每页绘制图像累计 6400 万像素。 */
  maxPageImagePixels?: number;
  maxPages?: number | null;
  maxGlyphs?: number | null;
  maxFigures?: number | null;
}
export function convertPdf(bytes: Uint8Array, options?: ConversionOptions): Promise<ConversionResult>;

export interface ReadingOptions {
  /** 正文字号，单位为像素，范围 12–28，默认 18。 */
  fontSize?: number;
  /** 无单位行距，范围 1.2–2.4，默认 1.8。 */
  lineHeight?: number;
  /** 图注字号，单位为像素，范围 10–24，默认 15。 */
  captionFontSize?: number;
  /** h1–h6 标题样式的缩放倍数，范围 0.75–1.5，默认 1。 */
  headingScale?: number;
  /** 内容最大宽度，单位为像素，范围 320–1200，默认 720。 */
  contentWidth?: number;
  normalizeBodyFont?: boolean;
  /** 隐藏识别出的重复页眉页脚，原始内容仍可恢复显示。 */
  hideRunning?: boolean;
}
/** 仅调整 v1 转换输出的阅读格式，不用于清洗任意 HTML。 */
export function formatHtml(html: string, options?: ReadingOptions, resources?: { limits?: ResourceLimits; signal?: AbortSignal }): Promise<string>;

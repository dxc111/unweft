export interface Diagnostic { page: number | null; stage: string; code: string; message: string }
export interface ConversionResult {
  html: string; pages: number; paragraphs: number; images: number; warnings: string[];
  diagnostics: Diagnostic[];
  /** 完成时已分配的 WASM 线性内存，不是浏览器的峰值常驻内存（RSS）。 */
  wasmMemoryBytes: number;
}
export interface ConversionOptions {
  password?: string; signal?: AbortSignal;
  reading?: ReadingOptions;
  onProgress?: (progress: { page: number; total: number; stage: string }) => void;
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
export function formatHtml(html: string, options?: ReadingOptions): Promise<string>;

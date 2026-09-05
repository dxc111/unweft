export interface ConversionResult {
  html: string;
  pages: number;
  paragraphs: number;
  images: number;
  warnings: string[];
}
export interface ConversionOptions {
  password?: string;
  signal?: AbortSignal;
  onProgress?: (progress: { page: number; total: number }) => void;
}
/** 在独立 Worker 中执行本地转换，输入字节始终由调用方持有。 */
export function convertPdf(bytes: Uint8Array, options?: ConversionOptions): Promise<ConversionResult>;

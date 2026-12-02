/**
 * The exact JSON contract shared by the Rust backend and both frontend fetch
 * wrappers. Keeping it generic lets each caller describe the shape of `data`.
 */
export interface ApiResponse<T = unknown> {
  success: boolean;
  message: string;
  data: T | null;
}

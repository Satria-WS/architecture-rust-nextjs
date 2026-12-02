import type { ApiResponse } from "@/types/api-response";

/**
 * Error thrown by the browser fetch wrapper so forms can show a human-readable
 * message without knowing about HTTP status codes.
 */
export class ApiError extends Error {
  readonly status: number;

  constructor(message: string, status: number) {
    super(message);
    this.name = "ApiError";
    this.status = status;
  }
}

/**
 * Browser-side API helper.
 *
 * Requests go to same-origin `/api/*`, which `next.config.mjs` rewrites to the
 * Rust backend. `credentials: "include"` tells the browser to send and accept
 * cookies; the JWT itself lives in an HttpOnly cookie and is never readable by
 * JavaScript.
 */
export async function apiClient<T>(
  path: string,
  options: RequestInit = {},
): Promise<ApiResponse<T>> {
  const headers = new Headers(options.headers);

  if (options.body && !headers.has("Content-Type")) {
    headers.set("Content-Type", "application/json");
  }

  let response: Response;

  try {
    response = await fetch(path, {
      ...options,
      headers,
      credentials: "include",
      cache: "no-store",
    });
  } catch {
    throw new ApiError("Unable to reach the server. Please try again.", 0);
  }

  let payload: ApiResponse<T>;

  try {
    payload = (await response.json()) as ApiResponse<T>;
  } catch {
    throw new ApiError("The server returned an unreadable response.", response.status);
  }

  if (!response.ok || !payload.success) {
    throw new ApiError(payload.message || "The request failed.", response.status);
  }

  return payload;
}

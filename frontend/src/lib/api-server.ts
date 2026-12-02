import { cookies } from "next/headers";

import type { ApiResponse } from "@/types/api-response";

/**
 * Server Component API helper.
 *
 * Server Components run on the Next.js server, not in the browser, so a plain
 * `fetch` does NOT automatically include the user's cookies. We explicitly read
 * them with `next/headers` and forward the `Cookie` header to the Rust API.
 * Without this step every protected request would look unauthenticated.
 */
export async function apiServer<T>(
  path: string,
  options: RequestInit = {},
): Promise<ApiResponse<T>> {
  const backendApiUrl = (
    process.env.BACKEND_API_URL ?? "http://localhost:3001"
  ).replace(/\/$/, "");

  const cookieStore = await cookies();
  const cookieHeader = cookieStore
    .getAll()
    .map((cookie) => `${cookie.name}=${cookie.value}`)
    .join("; ");

  const headers = new Headers(options.headers);

  if (cookieHeader) {
    headers.set("Cookie", cookieHeader);
  }
  if (options.body && !headers.has("Content-Type")) {
    headers.set("Content-Type", "application/json");
  }

  const response = await fetch(`${backendApiUrl}${path}`, {
    ...options,
    headers,
    cache: "no-store",
  });

  let payload: ApiResponse<T>;

  try {
    payload = (await response.json()) as ApiResponse<T>;
  } catch {
    throw new Error("The authentication server returned an unreadable response.");
  }

  return payload;
}

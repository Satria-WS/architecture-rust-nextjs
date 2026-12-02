import { apiClient } from "@/lib/api-client";

import type { AuthUser } from "../types/auth.types";

export interface RegisterInput {
  name: string;
  email: string;
  password: string;
}

export interface LoginInput {
  email: string;
  password: string;
}

/**
 * Browser calls always use `/api/auth/*`. The Next.js rewrite proxy turns that
 * into the Rust backend's `/auth/*` route and keeps the cookie same-origin.
 */
export async function registerUser(input: RegisterInput): Promise<AuthUser> {
  const response = await apiClient<AuthUser>("/api/auth/register", {
    method: "POST",
    body: JSON.stringify(input),
  });

  if (!response.data) {
    throw new Error("Registration succeeded but no user data was returned.");
  }

  return response.data;
}

export async function loginUser(input: LoginInput): Promise<AuthUser> {
  const response = await apiClient<AuthUser>("/api/auth/login", {
    method: "POST",
    body: JSON.stringify(input),
  });

  if (!response.data) {
    throw new Error("Login succeeded but no user data was returned.");
  }

  return response.data;
}

export async function logoutUser(): Promise<void> {
  await apiClient<null>("/api/auth/logout", {
    method: "POST",
  });
}

import { NextResponse, type NextRequest } from "next/server";

const AUTH_COOKIE_NAME = "auth_token";
const AUTH_PAGES = ["/login", "/register"];
const PROTECTED_PAGES = ["/dashboard"];

/**
 * Cheap edge-level route guard.
 *
 * This middleware only checks whether the session cookie exists. It cannot
 * verify the JWT signature here (the secret belongs on the Rust server), so the
 * dashboard Server Component still calls `/auth/me` for the authoritative
 * check. The cookie check avoids rendering a protected shell for obvious
 * guests, and keeps signed-in users away from the login/register pages.
 */
export function middleware(request: NextRequest) {
  const { pathname } = request.nextUrl;
  const hasSessionCookie = request.cookies.has(AUTH_COOKIE_NAME);
  const sessionExpired =
    request.nextUrl.searchParams.get("reason") === "session_expired";

  const isAuthPage = AUTH_PAGES.some(
    (page) => pathname === page || pathname.startsWith(`${page}/`),
  );
  const isProtectedPage = PROTECTED_PAGES.some(
    (page) => pathname === page || pathname.startsWith(`${page}/`),
  );

  if (isProtectedPage && !hasSessionCookie) {
    const loginUrl = request.nextUrl.clone();
    loginUrl.pathname = "/login";
    loginUrl.searchParams.set("next", pathname);
    return NextResponse.redirect(loginUrl);
  }

  // The dashboard sends invalid/expired sessions here with a reason flag.
  // Without this branch an expired cookie would bounce forever between
  // `/login` (cookie exists) and `/dashboard` (server rejects the JWT). Clear
  // the stale cookie and let the login page render.
  if (isAuthPage && hasSessionCookie && sessionExpired) {
    const response = NextResponse.next();
    response.cookies.set(AUTH_COOKIE_NAME, "", {
      path: "/",
      maxAge: 0,
      httpOnly: true,
      sameSite: "lax",
    });
    return response;
  }

  if (isAuthPage && hasSessionCookie) {
    const dashboardUrl = request.nextUrl.clone();
    dashboardUrl.pathname = "/dashboard";
    dashboardUrl.search = "";
    return NextResponse.redirect(dashboardUrl);
  }

  return NextResponse.next();
}

export const config = {
  matcher: ["/dashboard/:path*", "/login", "/register"],
};

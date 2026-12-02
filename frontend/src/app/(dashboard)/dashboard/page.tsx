import type { Metadata } from "next";
import { redirect } from "next/navigation";
import { CalendarDays, Mail, ShieldCheck, UserRound } from "lucide-react";

import {
  Card,
  CardContent,
  CardDescription,
  CardHeader,
  CardTitle,
} from "@/components/ui/card";
import type { AuthUser } from "@/features/auth/types/auth.types";
import { apiServer } from "@/lib/api-server";

export const metadata: Metadata = {
  title: "Dashboard",
};

// The page reads request cookies and calls the API on every visit, so it must
// never be cached or statically prerendered.
export const dynamic = "force-dynamic";

export default async function DashboardPage() {
  // Server-side fetch: `apiServer` forwards the browser's Cookie header.
  // This verifies the JWT signature and that the user still exists.
  const response = await apiServer<AuthUser>("/auth/me");

  if (!response.success || !response.data) {
    // The middleware cannot verify JWT signatures, so it may still see a
    // stale cookie. The reason flag tells it to clear that cookie and render
    // the login page instead of redirecting back here.
    redirect("/login?reason=session_expired");
  }

  const user = response.data;

  const memberSince = new Intl.DateTimeFormat("en-US", {
    dateStyle: "long",
  }).format(new Date(user.createdAt));

  return (
    <div className="space-y-8">
      <section className="space-y-2">
        <div className="inline-flex items-center gap-2 rounded-full border border-emerald-200 bg-emerald-50 px-3 py-1 text-xs font-medium text-emerald-700">
          <ShieldCheck className="h-4 w-4" aria-hidden="true" />
          Session verified by the Rust API
        </div>
        <h1 className="text-3xl font-bold tracking-tight">
          Welcome, {user.name}
        </h1>
        <p className="text-muted-foreground">
          This dashboard is a Server Component. It forwarded your HttpOnly
          session cookie to <code className="rounded bg-muted px-1.5 py-0.5 text-xs">GET /auth/me</code>{" "}
          before rendering.
        </p>
      </section>

      <section className="grid gap-4 md:grid-cols-2">
        <Card>
          <CardHeader>
            <CardTitle className="text-base">Profile</CardTitle>
            <CardDescription>Fresh data from Neon PostgreSQL.</CardDescription>
          </CardHeader>
          <CardContent className="space-y-4 text-sm">
            <div className="flex items-start gap-3">
              <UserRound className="mt-0.5 h-4 w-4 text-muted-foreground" aria-hidden="true" />
              <div>
                <p className="font-medium">{user.name}</p>
                <p className="capitalize text-muted-foreground">{user.role}</p>
              </div>
            </div>
            <div className="flex items-start gap-3">
              <Mail className="mt-0.5 h-4 w-4 text-muted-foreground" aria-hidden="true" />
              <div>
                <p className="font-medium">Email</p>
                <p className="text-muted-foreground">{user.email}</p>
              </div>
            </div>
            <div className="flex items-start gap-3">
              <CalendarDays className="mt-0.5 h-4 w-4 text-muted-foreground" aria-hidden="true" />
              <div>
                <p className="font-medium">Member since</p>
                <p className="text-muted-foreground">{memberSince}</p>
              </div>
            </div>
          </CardContent>
        </Card>

        <Card>
          <CardHeader>
            <CardTitle className="text-base">Session details</CardTitle>
            <CardDescription>What protects this request.</CardDescription>
          </CardHeader>
          <CardContent className="space-y-3 text-sm text-muted-foreground">
            <p>
              The JWT is stored in an <strong className="text-foreground">HttpOnly</strong>{" "}
              cookie. JavaScript on this page cannot read it, which limits the
              impact of XSS.
            </p>
            <p>
              The cookie is <strong className="text-foreground">SameSite=Lax</strong>{" "}
              and only becomes <strong className="text-foreground">Secure</strong>{" "}
              when the backend runs with <code className="rounded bg-muted px-1 py-0.5 text-xs">APP_ENV=production</code>.
            </p>
            <p className="break-all rounded-lg bg-muted px-3 py-2 font-mono text-xs text-foreground">
              user id: {user.id}
            </p>
          </CardContent>
        </Card>
      </section>
    </div>
  );
}

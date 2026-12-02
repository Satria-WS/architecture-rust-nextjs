import Link from "next/link";
import {
  ArrowRight,
  Database,
  LockKeyhole,
  ShieldCheck,
} from "lucide-react";

import { Card, CardContent } from "@/components/ui/card";

const features = [
  {
    icon: ShieldCheck,
    title: "Argon2 password hashing",
    description:
      "Passwords are hashed off the async runtime and never stored or logged in plain text.",
  },
  {
    icon: LockKeyhole,
    title: "HttpOnly JWT sessions",
    description:
      "Tokens live in Secure, HttpOnly cookies so client-side JavaScript cannot read them.",
  },
  {
    icon: Database,
    title: "PostgreSQL + SQLx",
    description:
      "Runtime-checked queries and embedded migrations keep deployment builds database-independent.",
  },
];

export default function LandingPage() {
  return (
    <div className="flex min-h-screen flex-col">
      <header className="border-b border-border bg-card">
        <div className="mx-auto flex h-16 w-full max-w-6xl items-center justify-between px-4">
          <Link href="/" className="text-base font-semibold tracking-tight">
            Auth Project
          </Link>
          <nav className="flex items-center gap-3 text-sm">
            <Link
              href="/login"
              className="rounded-lg px-3 py-2 font-medium text-muted-foreground hover:bg-muted hover:text-foreground"
            >
              Sign in
            </Link>
            <Link
              href="/register"
              className="rounded-lg bg-primary px-3 py-2 font-medium text-primary-foreground hover:bg-primary/90"
            >
              Get started
            </Link>
          </nav>
        </div>
      </header>

      <main className="flex-1">
        <section className="mx-auto flex w-full max-w-6xl flex-col items-center px-4 py-20 text-center sm:py-28">
          <span className="rounded-full border border-border bg-card px-3 py-1 text-xs font-medium uppercase tracking-wide text-muted-foreground">
            Next.js + Rust + PostgreSQL
          </span>
          <h1 className="mt-6 max-w-3xl text-4xl font-bold tracking-tight sm:text-5xl">
            Authentication built on fundamentals, not shortcuts.
          </h1>
          <p className="mt-5 max-w-2xl text-base leading-7 text-muted-foreground sm:text-lg">
            A full-stack example with Argon2 hashing, HttpOnly JWT cookies,
            case-insensitive accounts, rate limiting, and route protection.
          </p>
          <div className="mt-8 flex flex-col gap-3 sm:flex-row">
            <Link
              href="/register"
              className="inline-flex h-11 items-center justify-center gap-2 rounded-lg bg-primary px-6 text-sm font-medium text-primary-foreground shadow-sm hover:bg-primary/90"
            >
              Create an account
              <ArrowRight className="h-4 w-4" aria-hidden="true" />
            </Link>
            <Link
              href="/login"
              className="inline-flex h-11 items-center justify-center rounded-lg border border-border bg-card px-6 text-sm font-medium shadow-sm hover:bg-muted"
            >
              Sign in
            </Link>
          </div>
        </section>

        <section className="mx-auto w-full max-w-6xl px-4 pb-24">
          <div className="grid gap-4 md:grid-cols-3">
            {features.map((feature) => (
              <Card key={feature.title}>
                <CardContent className="space-y-3 p-6">
                  <feature.icon className="h-6 w-6 text-primary" aria-hidden="true" />
                  <h2 className="text-base font-semibold">{feature.title}</h2>
                  <p className="text-sm leading-6 text-muted-foreground">
                    {feature.description}
                  </p>
                </CardContent>
              </Card>
            ))}
          </div>
        </section>
      </main>

      <footer className="border-t border-border bg-card">
        <div className="mx-auto flex w-full max-w-6xl items-center justify-between px-4 py-6 text-sm text-muted-foreground">
          <span>Built with Next.js, Axum, and SQLx.</span>
          <Link href="/dashboard" className="hover:text-foreground">
            Dashboard
          </Link>
        </div>
      </footer>
    </div>
  );
}

import Link from "next/link";
import type { ReactNode } from "react";

import { Card, CardContent } from "@/components/ui/card";

/**
 * Centered card shell shared by `/login` and `/register`. The individual pages
 * stay thin and only render their form component.
 */
export default function AuthLayout({ children }: { children: ReactNode }) {
  return (
    <div className="flex min-h-screen items-center justify-center px-4 py-12">
      <div className="w-full max-w-md space-y-6">
        <div className="space-y-1 text-center">
          <Link href="/" className="text-lg font-semibold tracking-tight">
            Auth Project
          </Link>
          <p className="text-sm text-muted-foreground">
            Secure sessions, handled by the Rust API.
          </p>
        </div>

        <Card>
          <CardContent className="pt-6">{children}</CardContent>
        </Card>
      </div>
    </div>
  );
}

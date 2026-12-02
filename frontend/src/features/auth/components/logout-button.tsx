"use client";

import { useState } from "react";
import { useRouter } from "next/navigation";
import { LogOut } from "lucide-react";
import { toast } from "sonner";

import { Button } from "@/components/ui/button";
import { logoutUser } from "@/features/auth/services/auth-service";

export function LogoutButton() {
  const router = useRouter();
  const [isLoggingOut, setIsLoggingOut] = useState(false);

  async function handleLogout() {
    setIsLoggingOut(true);

    try {
      await logoutUser();
      toast.success("You have been signed out.");
      router.push("/login");
      router.refresh();
    } catch (error) {
      const message =
        error instanceof Error ? error.message : "Unable to sign out. Please try again.";
      toast.error(message);
    } finally {
      setIsLoggingOut(false);
    }
  }

  return (
    <Button
      variant="outline"
      size="sm"
      onClick={handleLogout}
      isLoading={isLoggingOut}
    >
      {!isLoggingOut ? <LogOut className="h-4 w-4" aria-hidden="true" /> : null}
      Sign out
    </Button>
  );
}

import { useEffect } from "react";
import type { UiThemeMode } from "../types/models";

export function useTheme(themeMode: UiThemeMode) {
  const resolvedTheme: UiThemeMode = themeMode === "light" ? "light" : "dark";

  useEffect(() => {
    document.documentElement.setAttribute("data-theme", resolvedTheme);
    document.documentElement.removeAttribute("data-density");
  }, [resolvedTheme]);

  return { resolvedTheme };
}

import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { getCurrentWindow } from "@tauri-apps/api/window";
import "./index.css";
import { App } from "./App";
import { DetachedErrorBoundary } from "./components/tabs/DetachedErrorBoundary";
import { DetachedSessionApp } from "./components/tabs/DetachedSessionApp";
import type { UiThemeMode } from "./types/models";

declare global {
  interface Window {
    __MALVISION_DETACHED_SESSION_ID__?: string;
    __MALVISION_INITIAL_THEME__?: UiThemeMode;
  }
}

function resolveDetachedSessionId(): string | null {
  if (
    typeof window.__MALVISION_DETACHED_SESSION_ID__ === "string" &&
    window.__MALVISION_DETACHED_SESSION_ID__.length > 0
  ) {
    return window.__MALVISION_DETACHED_SESSION_ID__;
  }

  try {
    const label = getCurrentWindow().label;
    if (label.startsWith("detached-") && label.length > "detached-".length) {
      return label.slice("detached-".length);
    }
  } catch {
    // Non-Tauri browser fallback handled below.
  }

  const fromQuery = new URLSearchParams(window.location.search).get("detachedSession");
  return fromQuery && fromQuery.length > 0 ? fromQuery : null;
}

const detachedSessionId = resolveDetachedSessionId();

const rootEl = document.getElementById("root");
if (rootEl) {
  createRoot(rootEl).render(
    <StrictMode>
      {detachedSessionId ? (
        <DetachedErrorBoundary sessionId={detachedSessionId}>
          <DetachedSessionApp sessionId={detachedSessionId} />
        </DetachedErrorBoundary>
      ) : (
        <App />
      )}
    </StrictMode>,
  );
}

import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import "./index.css";
import { App } from "./App";
import { DetachedSessionApp } from "./components/tabs/DetachedSessionApp";

const params = new URLSearchParams(window.location.search);
const detachedSessionId = params.get("detachedSession");

const rootEl = document.getElementById("root");
if (rootEl) {
  createRoot(rootEl).render(
    <StrictMode>
      {detachedSessionId ? (
        <DetachedSessionApp sessionId={detachedSessionId} />
      ) : (
        <App />
      )}
    </StrictMode>,
  );
}

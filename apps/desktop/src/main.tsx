import React from "react";
import ReactDOM from "react-dom/client";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import App from "./App";
import { installPerfDiagnostics } from "./lib/perf";
import { loadPalette } from "./store/app";
import "./styles.css";

// Apply the saved palette (and the system appearance) before the first render,
// so Classic never flashes Wise colours during launch.
document.documentElement.dataset.palette = loadPalette();
if (window.matchMedia("(prefers-color-scheme: dark)").matches) {
  document.documentElement.classList.add("dark");
  document.documentElement.style.colorScheme = "dark";
}

installPerfDiagnostics();

// Suppress the webview context menu on non-editable content so the UI behaves
// like a native app. Text fields keep their menu for cut/copy/paste.
document.addEventListener("contextmenu", (event) => {
  const target = event.target;
  if (
    target instanceof Element &&
    target.closest("input, textarea, [contenteditable='true']")
  ) {
    return;
  }
  event.preventDefault();
});

const queryClient = new QueryClient({
  defaultOptions: {
    queries: {
      retry: 1,
      refetchOnWindowFocus: false,
    },
  },
});

ReactDOM.createRoot(document.getElementById("root")!).render(
  <React.StrictMode>
    <QueryClientProvider client={queryClient}>
      <App />
    </QueryClientProvider>
  </React.StrictMode>,
);

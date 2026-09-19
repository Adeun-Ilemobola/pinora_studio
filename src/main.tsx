import React from "react";
import ReactDOM from "react-dom/client";
import App from "./App";

import { ThemeProvider } from "@/components/theme-provider";
import { warn, debug, trace, info, error } from "@tauri-apps/plugin-log";

import { Toaster } from "@/components/ui/sonner";

type ConsoleMethod = "log" | "debug" | "info" | "warn" | "error";

function formatConsoleArgs(args: unknown[]): string {
  return args
    .map((arg) => {
      if (typeof arg === "string") {
        return arg;
      }

      if (arg instanceof Error) {
        return arg.stack ?? arg.message;
      }

      try {
        return JSON.stringify(arg);
      } catch {
        return String(arg);
      }
    })
    .join(" ");
}

function forwardConsole(
  fnName: ConsoleMethod,
  logger: (message: string) => Promise<void>,
) {
  const original = console[fnName].bind(console);

  console[fnName] = (...args: unknown[]) => {
    original(...args);

    const message = formatConsoleArgs(args);

    void logger(message);
  };
}

forwardConsole("log", trace);
forwardConsole("debug", debug);
forwardConsole("info", info);
forwardConsole("warn", warn);
forwardConsole("error", error);


ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>
    <ThemeProvider defaultTheme="dark" storageKey="vite-ui-theme">
      <Toaster richColors position="top-right"/>
      <App />
    </ThemeProvider>
  </React.StrictMode>,
);

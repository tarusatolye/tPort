import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type { AppInfo, PortInfo, Settings } from "../types";

export function isTauriRuntime(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

// Tarayıcıda (npm run dev) arayüzü denemek için sahte veri
const ornek = (port: number, name: string, label: string, kind: PortInfo["kind"], stop = true, error: PortInfo["error"] = null): PortInfo => ({
  port, pid: port, name, label, kind, canOpen: kind === "dev" && !error, canStop: stop && !error, canRestart: stop,
  error, output: error ? "Error: listen EADDRINUSE" : null
});
let mockPorts: PortInfo[] = [
  ornek(3000, "kurumsal-site", "Next.js", "dev"),
  ornek(4001, "arkimetre", "Django", "dev"),
  ornek(5173, "tMonitor", "Vite", "dev"),
  ornek(8000, "yetki", "Django", "dev", true, "exited"),
  ornek(445, "System", "", "system", false),
  ornek(5432, "postgres", "PostgreSQL", "database")
];
let mockSettings: Settings = { language: "tr", theme: "system", startAtLogin: false, autoUpdateCheck: true, lastUpdateCheck: 0 };

export const getPorts = (): Promise<PortInfo[]> => (isTauriRuntime() ? invoke("get_ports") : Promise.resolve(mockPorts));
export const stopPort = (port: number, pid: number): Promise<void> => {
  if (isTauriRuntime()) return invoke("stop_port", { port, pid });
  mockPorts = mockPorts.filter((p) => p.port !== port);
  return Promise.resolve();
};
export const restartPort = (port: number, pid: number): Promise<void> =>
  isTauriRuntime() ? invoke("restart_port", { port, pid }) : Promise.resolve();
export const openPort = (port: number): Promise<void> =>
  isTauriRuntime() ? invoke("open_port", { port }) : Promise.resolve(void window.open(`http://localhost:${port}`, "_blank", "noopener"));
export const getSettings = (): Promise<Settings> => (isTauriRuntime() ? invoke("get_settings") : Promise.resolve(mockSettings));
export const updateSettings = (settings: Settings): Promise<Settings> => {
  if (isTauriRuntime()) return invoke("update_settings", { settings });
  mockSettings = settings;
  return Promise.resolve(settings);
};
export const getAppInfo = (): Promise<AppInfo> =>
  isTauriRuntime() ? invoke("get_app_info") : Promise.resolve({ version: __APP_VERSION__, platform: "browser", configPath: "(önizleme)" });
export const resizePopup = (height: number) => (isTauriRuntime() ? invoke<void>("resize_popup", { height }) : Promise.resolve());
export const openUrl = (url: string) =>
  isTauriRuntime() ? invoke<void>("open_url", { url }) : Promise.resolve(void window.open(url, "_blank", "noopener"));
export const openSettings = () => (isTauriRuntime() ? invoke<void>("open_settings") : Promise.resolve());

export async function onEventPayload<T>(name: string, cb: (payload: T) => void): Promise<UnlistenFn> {
  if (!isTauriRuntime()) return () => {};
  return listen<T>(name, (e) => cb(e.payload));
}
export const onEvent = (name: string, cb: () => void): Promise<UnlistenFn> => onEventPayload(name, cb);

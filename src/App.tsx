import React, { useEffect, useRef, useState } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { getSettings, isTauriRuntime, onEvent, updateSettings } from "./api/tauri";
import { checkForUpdate, gunGectiMi } from "./updater";
import { Popup } from "./components/Popup";
import { SettingsView } from "./components/SettingsView";
import type { Settings } from "./types";

const TEMALAR = ["karanlik", "modern", "sage", "ocean", "forest", "sunset", "violet", "sand"];
const acikSistem = () => window.matchMedia("(prefers-color-scheme: light)");

function windowLabel(): string {
  if (isTauriRuntime()) return getCurrentWindow().label;
  return new URLSearchParams(window.location.search).get("view") === "settings" ? "pencere" : "main";
}

export const App: React.FC = () => {
  const [settings, setSettings] = useState<Settings | null>(null);
  const ref = useRef<Settings | null>(null);
  ref.current = settings;
  const [newVersion, setNewVersion] = useState<string | null>(null);
  const label = windowLabel();
  const load = () => void getSettings().then(setSettings);

  useEffect(() => {
    load();
    let un: (() => void) | undefined;
    void onEvent("config-changed", load).then((u) => (un = u));
    return () => un?.();
  }, []);

  useEffect(() => {
    if (!settings) return;
    const apply = () => {
      const tema = settings.theme === "system" ? (acikSistem().matches ? "modern" : "karanlik") : settings.theme;
      const root = document.documentElement;
      TEMALAR.forEach((c) => root.classList.remove(`theme-${c}`));
      root.classList.add(`theme-${TEMALAR.includes(tema) ? tema : "karanlik"}`);
    };
    apply();
    const mq = acikSistem();
    mq.addEventListener("change", apply);
    return () => mq.removeEventListener("change", apply);
  }, [settings?.theme]);

  useEffect(() => {
    document.documentElement.lang = settings?.language ?? "tr";
    document.body.classList.toggle("is-popup", label === "main");
  }, [settings?.language, label]);

  // Otomatik güncelleme denetimi: açılır pencerede (her zaman yüklü), açılışta ve günde bir.
  const auto = settings?.autoUpdateCheck;
  useEffect(() => {
    if (label !== "main" || !auto || !isTauriRuntime()) return;
    const run = () => {
      const cur = ref.current;
      if (!cur || !gunGectiMi(cur.lastUpdateCheck)) return;
      void checkForUpdate()
        .then((u) => {
          setNewVersion(u ? u.version : null);
          return updateSettings({ ...cur, lastUpdateCheck: Date.now() });
        })
        .catch(() => undefined);
    };
    const first = window.setTimeout(run, 5000);
    const every = window.setInterval(run, 60 * 60 * 1000);
    return () => { window.clearTimeout(first); window.clearInterval(every); };
  }, [label, auto]);

  if (!settings) return null;
  return label === "pencere" ? (
    <SettingsView settings={settings} reload={load} />
  ) : (
    <Popup lang={settings.language} newVersion={newVersion} />
  );
};

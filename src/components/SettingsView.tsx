import React, { useEffect, useState } from "react";
import { getAppInfo, onEventPayload, openUrl, updateSettings } from "../api/tauri";
import { t } from "../i18n";
import { checkForUpdate, downloadAndInstall, restart, type UpdateState } from "../updater";
import type { AppInfo, Settings } from "../types";
import {
  AyarlarSayfasi, GenelBolumu, GuncellemeKarti, HakkindaSayfasi, TemaBolumu, UygulamaKabugu, YanMenu, YAN_AYARLAR, YAN_HAKKINDA
} from "./ayarlar";

const REPO = "https://github.com/tarusatolye/tPort";
const UCUNCU_TARAF = [
  { ad: "Tauri", lisans: "Apache-2.0 / MIT", url: "https://github.com/tauri-apps/tauri" },
  { ad: "React", lisans: "MIT", url: "https://github.com/facebook/react" },
  { ad: "lucide-react", lisans: "ISC", url: "https://github.com/lucide-icons/lucide" },
  { ad: "Tailwind CSS", lisans: "MIT", url: "https://github.com/tailwindlabs/tailwindcss" },
  { ad: "sysinfo (Rust)", lisans: "MIT", url: "https://github.com/GuillaumeGomez/sysinfo" },
  { ad: "netstat2 (Rust)", lisans: "MIT / Apache-2.0", url: "https://github.com/ohadravid/netstat2-rs" },
  { ad: "windows-rs (Rust)", lisans: "MIT / Apache-2.0", url: "https://github.com/microsoft/windows-rs" }
];

export const SettingsView: React.FC<{ settings: Settings; reload: () => void }> = ({ settings: s, reload }) => {
  const lang = s.language;
  const [info, setInfo] = useState<AppInfo | null>(null);
  const [update, setUpdate] = useState<UpdateState>({ kind: "idle" });
  const [sayfa, setSayfa] = useState<string>(YAN_AYARLAR);
  const save = (next: Settings) => void updateSettings(next).then(reload);

  useEffect(() => { void getAppInfo().then(setInfo); }, []);
  // Rust (açılır pencere dişlisi, tepsi «Ayarlar…») sayfayı açtırır.
  useEffect(() => {
    let un: (() => void) | undefined;
    void onEventPayload<string>("navigate", (id) => setSayfa(id)).then((u) => (un = u));
    return () => un?.();
  }, []);

  const runUpdate = async () => {
    setUpdate({ kind: "checking" });
    try {
      const u = await checkForUpdate();
      save({ ...s, lastUpdateCheck: Date.now() });
      if (!u) return setUpdate({ kind: "none" });
      setUpdate({ kind: "downloading", version: u.version, percent: null });
      await downloadAndInstall((percent) => setUpdate({ kind: "downloading", version: u.version, percent }));
      setUpdate({ kind: "ready", version: u.version });
    } catch (e) {
      console.error(e);
      setUpdate({ kind: "error", message: String(e) });
    }
  };

  const simge = <img src="/logo.svg" alt="" />;
  const surum = info?.version ?? "";

  return (
    <UygulamaKabugu
      uygulama="tPort" simge={simge} surum={surum} onBaglanti={(u) => void openUrl(u)}
      yan={<YanMenu dil={lang} ogeler={[]} aktif={sayfa} onSec={setSayfa} />}
    >
      {sayfa === YAN_HAKKINDA ? (
        <HakkindaSayfasi
          dil={lang} uygulama="tPort" simge={simge} surum={surum} aciklama={t(lang, "aboutDesc")}
          depoUrl={REPO} sozlesmeUrl={`${REPO}/blob/main/KULLANIM-SOZLESMESI.md`} ucuncuTaraf={UCUNCU_TARAF}
          onBaglanti={(u) => void openUrl(u)}
          guncelleme={
            <GuncellemeKarti
              dil={lang} durum={update} otomatik={s.autoUpdateCheck}
              onOtomatik={(v) => save({ ...s, autoUpdateCheck: v })}
              onDenetle={() => void runUpdate()} onYenidenBaslat={() => void restart()}
            />
          }
        />
      ) : (
        <AyarlarSayfasi
          dil={lang}
          tema={<TemaBolumu dil={lang} tema={s.theme} onDegis={(theme) => save({ ...s, theme })} />}
          genel={
            <GenelBolumu
              dil={lang} onDil={(language) => save({ ...s, language })}
              giristeBaslat={s.startAtLogin} onGiristeBaslat={(startAtLogin) => save({ ...s, startAtLogin })}
              ayarDosyasi={info?.configPath}
            />
          }
        />
      )}
    </UygulamaKabugu>
  );
};

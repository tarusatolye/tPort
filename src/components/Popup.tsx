import React, { useCallback, useEffect, useRef, useState } from "react";
import { Copy, ExternalLink, RotateCcw, Settings as Disli, Square, Unplug } from "lucide-react";
import { getPorts, openPort, openSettings, resizePopup, restartPort, stopPort } from "../api/tauri";
import { t, type Lang } from "../i18n";
import type { PortInfo } from "../types";
import { BosDurum, Dugme, Kart, SecimIzgarasi, SimgeDugmesi, UygulamaKabugu } from "./ayarlar";

/** «Diğer» grubunda sistem süreçleri en altta. */
const SIRA = { dev: 0, database: 1, other: 2, system: 3 } as const;
type Suzgec = "all" | "dev" | "other";
const HATA = { exited: "exited", "no-port": "noPort", "start-failed": "startFailed" } as const;

interface Props {
  lang: Lang;
  newVersion?: string | null;
}

export const Popup: React.FC<Props> = ({ lang, newVersion }) => {
  const [ports, setPorts] = useState<PortInfo[] | null>(null);
  const [ara, setAra] = useState("");
  const [suzgec, setSuzgec] = useState<Suzgec>("all");
  const [mesgul, setMesgul] = useState<number[]>([]);
  const [durmadi, setDurmadi] = useState<number[]>([]);
  const [onay, setOnay] = useState<string | null>(null);
  const [kopya, setKopya] = useState<number | null>(null);
  const shell = useRef<HTMLDivElement>(null);

  const yenile = useCallback(() => void getPorts().then(setPorts).catch(console.error), []);

  // Liste yalnız pencere öndeyken tazelenir (odak kaybında pencere gizlenir).
  useEffect(() => {
    yenile();
    const every = window.setInterval(() => document.hasFocus() && yenile(), 3000);
    window.addEventListener("focus", yenile);
    return () => { window.clearInterval(every); window.removeEventListener("focus", yenile); };
  }, [yenile]);

  useEffect(() => {
    const el = shell.current;
    if (!el) return;
    const send = () => void resizePopup(Math.ceil(el.getBoundingClientRect().height));
    const ro = new ResizeObserver(send);
    ro.observe(el);
    send();
    return () => ro.disconnect();
  }, []);

  const calistir = async (p: PortInfo, is: () => Promise<void>) => {
    setMesgul((m) => [...m, p.port]);
    setDurmadi((d) => d.filter((x) => x !== p.port));
    try {
      await is();
    } catch (e) {
      console.error(e);
      setDurmadi((d) => [...d, p.port]);
    }
    setMesgul((m) => m.filter((x) => x !== p.port));
    yenile();
  };
  const durdur = (p: PortInfo) => calistir(p, () => stopPort(p.port, p.pid));

  const q = ara.trim().toLocaleLowerCase(lang);
  const gorunen = (ports ?? []).filter((p) => !q || `${p.port} ${p.name} ${p.label}`.toLocaleLowerCase(lang).includes(q));
  const gruplar = (["dev", "other"] as const)
    .filter((g) => suzgec === "all" || suzgec === g)
    .map((g) => ({ g, satirlar: gorunen.filter((p) => (p.kind === "dev") === (g === "dev")).sort((a, b) => SIRA[a.kind] - SIRA[b.kind]) }))
    .filter((x) => x.satirlar.length > 0);

  const rozet = (p: PortInfo) => {
    const ad = p.kind === "database" ? t(lang, "database") : p.kind === "system" ? t(lang, "system") : p.label;
    const renk = p.error ? "is-danger" : p.kind === "system" ? "is-neutral" : "is-success";
    return ad ? <span className={`tarus-badge ${renk}`} title={p.label || undefined}>{ad}</span> : null;
  };

  return (
    <div ref={shell} className="pm-kabuk-kok">
      <UygulamaKabugu
        kip="kompakt" uygulama="tPort" simge={<img src="/logo.svg" alt="" />} surum=""
        baslikSag={<SimgeDugmesi simge={Disli} etiket={t(lang, "settings")} onClick={() => void openSettings()} />}
      >
        <input className="tarus-input tp-ara" placeholder={t(lang, "search")} aria-label={t(lang, "search")} value={ara} onChange={(e) => setAra(e.target.value)} />
        <SecimIzgarasi<Suzgec>
          sutun={3} deger={suzgec} onSec={setSuzgec}
          secenekler={(["all", "dev", "other"] as const).map((v) => ({ deger: v, etiket: t(lang, v) }))}
        />

        {ports && gruplar.length === 0 && <BosDurum kompakt simge={Unplug} baslik={t(lang, ports.length ? "noMatch" : "noPorts")} />}

        <div className="tp-liste">
        {gruplar.map(({ g, satirlar }) => {
          const durabilen = satirlar.filter((p) => p.canStop);
          return (
            <Kart
              key={g}
              baslik={t(lang, g)}
              sag={
                <SimgeDugmesi
                  simge={Square} disabled={!durabilen.length}
                  gorunum={onay === g ? "tehlike" : "ikincil"}
                  etiket={t(lang, onay === g ? "confirmStop" : "stopGroup")}
                  onBlur={() => setOnay(null)}
                  onClick={() => {
                    if (onay !== g) return setOnay(g);
                    setOnay(null);
                    durabilen.forEach((p) => void durdur(p));
                  }}
                />
              }
            >
              {satirlar.map((p) => {
                const bekliyor = mesgul.includes(p.port);
                return (
                  <div key={p.port} className="tp-oge">
                    <div className="tp-satir">
                      <div className="tp-ad">
                        <span className="tp-baslik" title={p.name}>{p.name}</span>
                        <span className="tp-alt">{rozet(p)}:{p.port}</span>
                      </div>
                      <SimgeDugmesi simge={ExternalLink} etiket={t(lang, "open")} disabled={!p.canOpen || bekliyor} onClick={() => void openPort(p.port)} />
                      <SimgeDugmesi simge={RotateCcw} etiket={t(lang, "restart")} disabled={!p.canRestart || bekliyor} onClick={() => void calistir(p, () => restartPort(p.port, p.pid))} />
                      <SimgeDugmesi simge={Square} etiket={t(lang, "stop")} disabled={!p.canStop || bekliyor} onClick={() => void durdur(p)} />
                    </div>
                    {(p.error || durmadi.includes(p.port)) && (
                      <div className="tp-hata">
                        <span>{t(lang, p.error ? HATA[p.error] : "stopFailed")}</span>
                        {p.output && (
                          <Dugme simge={Copy} onClick={() => void navigator.clipboard.writeText(p.output!).then(() => setKopya(p.port))}>
                            {t(lang, kopya === p.port ? "copied" : "output")}
                          </Dugme>
                        )}
                      </div>
                    )}
                  </div>
                );
              })}
            </Kart>
          );
        })}
        </div>

        {newVersion && (
          <Dugme gorunum="birincil" className="pop-guncelleme" onClick={() => void openSettings()}>
            {t(lang, "updateBanner").replace("{0}", newVersion)}
          </Dugme>
        )}
      </UygulamaKabugu>
    </div>
  );
};

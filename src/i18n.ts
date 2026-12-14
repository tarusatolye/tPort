const tr = {
  settings: "Ayarlar", search: "Port, proje ya da süreç ara", all: "Tümü", dev: "Geliştirme", other: "Diğer",
  database: "Veritabanı", system: "Sistem", open: "Tarayıcıda aç", restart: "Yeniden başlat", stop: "Durdur",
  stopGroup: "Gruptakileri durdur", confirmStop: "Durdurmak için bir daha basın", output: "Çıktı", copied: "Kopyalandı",
  exited: "Başlar başlamaz kapandı", noPort: "Port açılmadı", startFailed: "Başlatılamadı", stopFailed: "Durdurulamadı",
  noPorts: "Açık port yok", noMatch: "Eşleşen port yok", updateBanner: "Yeni sürüm hazır: {0}",
  aboutDesc: "Açık portları ve geliştirme sunucularını menü çubuğundan yönetin."
};
const en: typeof tr = {
  settings: "Settings", search: "Search port, project or process", all: "All", dev: "Development", other: "Other",
  database: "Database", system: "System", open: "Open in browser", restart: "Restart", stop: "Stop",
  stopGroup: "Stop this group", confirmStop: "Click again to stop", output: "Output", copied: "Copied",
  exited: "Exited right after start", noPort: "Port did not open", startFailed: "Could not start", stopFailed: "Could not stop",
  noPorts: "No open ports", noMatch: "No matching port", updateBanner: "New version available: {0}",
  aboutDesc: "Manage open ports and dev servers from the menu bar."
};
export type Lang = "tr" | "en";
export const t = (lang: Lang, key: keyof typeof tr): string => (lang === "en" ? en : tr)[key];

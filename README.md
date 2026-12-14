<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/readme/afis-koyu.svg">
  <source media="(prefers-color-scheme: light)" srcset="docs/readme/afis-acik.svg">
  <img alt="tPort — macOS ve Windows" src="docs/readme/afis-koyu.svg" width="100%">
</picture>

<p align="center">
  <a href="LICENSE"><img alt="Lisans: MIT" src="https://img.shields.io/github/license/tarusatolye/tPort?style=flat-square&color=c8b89a&labelColor=0c0b0a&label=lisans"></a>
  <img alt="Platform: macOS ve Windows" src="https://img.shields.io/badge/platform-macOS%20%C2%B7%20Windows-c8b89a?style=flat-square&labelColor=0c0b0a">
  <a href="https://github.com/tarusatolye/tPort/releases/latest"><img alt="Son sürüm" src="https://img.shields.io/github/v/release/tarusatolye/tPort?style=flat-square&color=c8b89a&labelColor=0c0b0a&label=s%C3%BCr%C3%BCm"></a>
</p>

**tPort**, bilgisayarda açık portları ve geliştirme sunucularını sistem tepsisinden ya da menü çubuğundan gösteren; tek tıkla tarayıcıda açan, durduran ve yeniden başlatan, macOS ve Windows için tek kod tabanlı (Tauri 2 · Rust + React/TypeScript) hafif bir uygulamadır.

<table>
  <tr>
    <td width="32%"><img src="docs/readme/ekran-ana.png" alt="Açılır pencere: açık portlar (örnek veri)"></td>
    <td width="68%"><img src="docs/readme/ekran-ayarlar.png" alt="Ayarlar: tema ve genel seçenekler"></td>
  </tr>
  <tr>
    <td align="center"><sub><b>01</b> · AÇILIR PENCERE</sub></td>
    <td align="center"><sub><b>02</b> · AYARLAR</sub></td>
  </tr>
</table>

### ◢ Ne yapar

- **Port listesi:** dinlenen her TCP portu; süreç, çatı (Next.js, Vite, Django, Node…) ve proje klasörünün adı.
- **İki grup:** geliştirme sunucuları üstte; veritabanları, öteki uygulamalar ve sistem süreçleri altta.
- **Aç, durdur, yeniden başlat:** tek tek ya da bir grubun tamamını durdurur.
- **Başarısız başlatma:** nedeni satırda görünür, sürecin çıktısı kopyalanır.
- **Arama ve süzgeç:** port, proje ya da süreç adına göre.
- **Güvenli sınır:** sistem süreçleri ve yetkisi okunamayan süreçler durdurulamaz; yönetici yetkisi istemez.
- **Türkçe / English arayüz**, temalar, girişte başlat.

### ◢ Kurulum

[**Son sürümü indir →**](https://github.com/tarusatolye/tPort/releases/latest)

- **Windows:** kurulum dosyasını çalıştırın. SmartScreen uyarı verirse «Ek bilgi → Yine de çalıştır»ı seçin.
- **macOS:** henüz hazır paket yok; kaynaktan derlenir.

Uygulama yeni sürümü kendi denetler; Hakkında sayfasından da güncellenebilir.

<details>
<summary><b>Kaynaktan derleme</b></summary>

Node.js 20 ya da üstü, Rust (stable) ve macOS 11+ ya da Windows 10/11 gerekir.

```bash
npm ci
npm run tauri build
cargo test --manifest-path src-tauri/Cargo.toml
```

</details>

### ◢ Notlar ve sınırlar

- Yalnız TCP dinleyen portlar gösterilir.
- Yeniden başlatma, sürecin komutunu, çalışma klasörünü ve ortamını yineler; her sunucunun aynı biçimde açılacağı garanti edilmez.
- Windows'ta denendi. macOS tarafı henüz derlenmedi ve denenmedi.
- Fikir [Blink](https://github.com/megootronic/Blink) uygulamasından; kod, ad ve görseller tPort'a özgüdür.

### ◢ Lisans

[MIT](LICENSE) © 2026 Tarus. Kullanım koşulları ve sorumluluk reddi: [KULLANIM-SOZLESMESI.md](KULLANIM-SOZLESMESI.md).

---

<details>
<summary><b>English</b></summary>

**tPort** is a lightweight app (Tauri 2 · Rust + React/TypeScript) for macOS and Windows that lists listening ports and dev servers from the system tray or menu bar, and opens, stops or restarts them. No admin rights needed. Ready-made installers are Windows-only for now. Get it from [Releases](https://github.com/tarusatolye/tPort/releases/latest). MIT licensed.

</details>

<p align="center"><sub><a href="https://tarus.tr">tarus.tr</a> · <a href="mailto:bilgi@tarus.tr">bilgi@tarus.tr</a> · PAFTA 15 · PORT · ÇARŞAMBA, SAMSUN</sub></p>

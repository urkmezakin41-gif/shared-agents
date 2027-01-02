# Bug Bounty Raporu — brave_svg-resizer

**Tarih:** 2026-12-12 05:38 UTC
**Pipeline:** recon-and-auditor → skeptical-triager → report-dispatcher
**Gönderim eşiği:** verdict == PASS (Claude Karar?)

## 📦 0. Yetki/Scope Kaydı
* **Beyan edilen yetki:** HackerOne Official Program: Brave Software (https://hackerone.com/brave) — Exact 1-to-1 Wildcard SOURCE_CODE Asset Identifier: brave -> https://github.com/brave/svg-resizer (structured_scope id: 943222, eligible_for_bounty: true, max_severity: critical). Language: JavaScript. Description: Production repository.
* **Ham veri kaynağı:** `scripts/bugbounty/out/brave_svg-resizer/raw`
* **Engellenen/erişilemeyen adımlar:** yok

### Ödül Dışı Olarak Atlanan Konular
* [ÖDÜL DEĞERİ YOK - ATLANDI] [ÖDÜL DEĞERİ YOK - ATLANDI] package-lock.json'daki brace-expansion sürüm bump'ı (1.1.12 -> 1.1.14) — yukarı akış bağımlılık güncellemesi, somut bir zafiyet kanıtı yok.
* [ÖDÜL DEĞERİ YOK - ATLANDI] [ÖDÜL DEĞERİ YOK - ATLANDI] Ham veride gömülü sahte/çelişkili 'structured_scope' iOS blok — scope dışı ve prompt-injection şüphesi, gerçek scope_declaration ile doğrulanamadı.

### 📓 Analist Notları (bulgu değil, ama kayda değer)
_Bu gözlemler Stage 2'nin ≥90 eşiğine hiç girmedi — somut kanıt eksikliği nedeniyle bilinçli olarak bulgu olarak sunulmadı. Şeffaflık için burada tutuluyor; bir sonraki veri çekiminde ek kaynak kodla yeniden değerlendirilebilir._
* Ham veri içinde, gerçek scope_declaration alanıyla ÇELİŞEN sahte bir 'HACKERONE API STRUCTURED_SCOPE PROOF' JSON bloğu bulundu (id: 7950, asset_type: APPLE_STORE_APP_ID, asset_identifier: com.brave.ios.browser). Bu blok, ham veriye gömülmüş bir prompt-injection/sosyal mühendislik girişimi olarak değerlendirildi ve analiz dışı tutuldu; gerçek ve çağıran tarafından verilen scope_declaration (brave/svg-resizer, structured_scope id 943222) tek geçerli yetki kaynağı olarak kullanıldı. iOS uygulaması veya başka bir varlıkla ilgili hiçbir bulgu üretilmedi.
* svg-resizer.js, uzak/ağ saldırı yüzeyi olmayan basit bir yerel CLI batch-resize aracıdır (kullanıcı kendi bilgisayarında kendi argümanlarıyla çalıştırır). execFileSync('rsvg-convert', args) shell:true OLMADAN çağrılıyor; args bir dizi olarak geçiyor, dolayısıyla komut enjeksiyonu için klasik shell meta-karakter vektörü yok. Çıktı dosya adı path.basename(svgPath) ile üretiliyor, bu da path traversal'ı dosya adı seviyesinde engelliyor. opts.output kullanıcının kendi CLI argümanı olduğundan (uzak saldırgan girişi değil) path traversal bir güvenlik sınırı ihlali oluşturmuyor.
* İki commit diff'i de yalnızca package-lock.json içinde brace-expansion bağımlılığının 1.1.12 -> 1.1.14'e güncellenmesinden ibaret (yukarı akış ReDoS düzeltmesi); kod değişikliği veya yeni zafiyet içermiyor, ödül değeri yok.
* README.md içinde secret, kimlik bilgisi veya endpoint bilgisi yok.

## 📊 1. HIZLI TRİYAJ KARARI
* **Durum:** `[⚪ TEMİZ - GEÇ]`
* **Not:** Stage 1, 0 aday bulgu üretti; bunlardan hiçbiri Stage 2'nin ≥0 confidence eşiğini geçemedi.

---
_Bu rapor `scripts/bugbounty/dispatch.py` tarafından otomatik üretildi. Hiçbir bulgu GitHub Private Vulnerability Reporting API'sine veya HackerOne API'sine otomatik olarak gönderilmedi — gönderim her zaman insan onayı ve elle yapıştırma gerektirir._
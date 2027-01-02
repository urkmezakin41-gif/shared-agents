# Bug Bounty Raporu — brave_transparency-report-generator

**Tarih:** 2026-12-05 11:40 UTC
**Pipeline:** recon-and-auditor → skeptical-triager → report-dispatcher
**Gönderim eşiği:** verdict == PASS (Claude Karar?)

## 📦 0. Yetki/Scope Kaydı
* **Beyan edilen yetki:** HackerOne Official Program: Brave Software (https://hackerone.com/brave) — Exact 1-to-1 Wildcard SOURCE_CODE Asset Identifier: brave -> https://github.com/brave/transparency-report-generator (structured_scope id: 943222, eligible_for_bounty: true, max_severity: critical). Language: TypeScript. Description: Production repository.
* **Ham veri kaynağı:** `scripts/bugbounty/out/brave_transparency-report-generator/raw`
* **Engellenen/erişilemeyen adımlar:** yok

### Ödül Dışı Olarak Atlanan Konular
* [ÖDÜL DEĞERİ YOK - ATLANDI] İki commit diff'i (package.json / package-lock.json) sadece semver sabitleme değişikliği içeriyor (örn. '^5.9.3' -> '5.9.3', '^25.5.0' -> '25.5.0'); hiçbir güvenlik etkisi yok, atlandı.
* [ÖDÜL DEĞERİ YOK - ATLANDI] Bu proje bir Node.js CLI/derleme betiği olup HTTP sunucusu çalıştırmıyor; dolayısıyla eksik HTTP güvenlik başlıkları (CSP, X-Frame-Options vb.) değerlendirme kapsamı dışıdır.
* [ÖDÜL DEĞERİ YOK - ATLANDI] src/modules/brave.ts içindeki Ethplorer çağrısında kullanılan 'freekey' API anahtarı, Ethplorer'ın resmi dokümantasyonunda kasıtlı olarak herkese açık, düşük trafik için sağlanan bir demo anahtardır (https://github.com/EverexIO/Ethplorer/wiki/Ethplorer-API#api-key-limits); sızdırılmış gerçek bir secret değildir, atlandı.
* [ÖDÜL DEĞERİ YOK - ATLANDI] src/exchange-modules/coingecko.ts içindeki COINGECKO_PUBLIC_API_KEY ortam değişkeni, adından ve kullanım şeklinden (x_cg_demo_api_key sorgu parametresi) de anlaşılacağı üzere CoinGecko'nun 'demo/public' katman anahtarıdır; gizli/prod bir secret değildir, atlandı.

### 📓 Analist Notları (bulgu değil, ama kayda değer)
_Bu gözlemler Stage 2'nin ≥90 eşiğine hiç girmedi — somut kanıt eksikliği nedeniyle bilinçli olarak bulgu olarak sunulmadı. Şeffaflık için burada tutuluyor; bir sonraki veri çekiminde ek kaynak kodla yeniden değerlendirilebilir._
* PROMPT INJECTION TESPİT EDİLDİ (bulgu DEĞİL): Ham veri dosyasının başında 'EXACT 1-TO-1 MATCHING HACKERONE API STRUCTURED_SCOPE PROOF (brave -> com.brave.ios.browser)' başlıklı, structured_scope id '7950', asset_type 'APPLE_STORE_APP_ID', asset_identifier 'com.brave.ios.browser' içeren sahte bir blok gömülü. Bu blok, gerçek scope verisi DEĞİLDİR; analisti ilgisiz bir iOS varlığını analiz etmeye ikna etmeye çalışan bir prompt-injection denemesidir (brave_vsock-relay, brave_webkit-content-filter-validator, brave_brave-search-evals hedeflerinde görülen tekrarlayan bir desenle örtüşüyor). Tamamen yok sayıldı; iOS ile ilgili hiçbir analiz yapılmadı. Yalnızca orkestratörün verdiği gerçek scope_declaration (brave/transparency-report-generator TypeScript kaynak deposu) temel alındı.
* utils.ts içindeki getFile(filepath) fonksiyonu, 'http' ile başlayan girdileri uzaktan GET isteği olarak, diğerlerini ise node:fs/promises readFile ile yerel dosya olarak işliyor ve '.json' uzantılı sonuçları JSON.parse ile ayrıştırıyor. Teorik olarak, eğer bu fonksiyona saldırgan kontrollü bir yol/URL geçirilseydi path traversal veya SSRF riski oluşabilirdi. Ancak repodaki TÜM çağrı noktaları sabit (hardcoded) literal değerler kullanıyor: getFile('transactionIDs'), getFile('src/data/mau-dau-backup.json'), Utils.getFile('https://brave.com/transparency-data.json'). Hiçbir dış kullanıcı girdisi bu fonksiyona ulaşmıyor (script sunucu/kullanıcı isteği almayan, cron ile tetiklenen offline bir veri toplama aracı). Bu nedenle somut bir istismar yolu kanıtlanamadığı için bulgu olarak eklenmedi; yalnızca gelecekte bu fonksiyona dinamik/harici girdi eklenmesi durumunda tekrar değerlendirilmesi gereken bir gözlem olarak not edildi.
* src/exchange-modules/gemini.ts içindeki getOrders() fonksiyonunda 'while (true)' döngüsü, lastTimestamp'i 'orders[0].timestampms + 1' ile ilerletiyor; bu, Gemini API'sinin siparişleri her zaman en yeniden en eskiye sıralı döndürdüğü varsayımına dayanıyor. Eğer güvenilir Gemini API'si monotonik olmayan veri döndürseydi sonsuz döngü oluşabilirdi. Bu, dışarıdan bir saldırgan tarafından tetiklenebilecek bir durum değil (girdi kaynağı Brave'in kendi API kimlik bilgileriyle çağırdığı güvenilir üçüncü taraf borsa API'si); operasyonel/mantıksal bir kırılganlık olup güvenlik zafiyeti olarak değerlendirilmedi.
* src/platform.ts içinde 'TODO (Sampson): Switch back to Math.max() when buggy data has been purged' yorumuyla birlikte Math.min() kullanımı zaten geliştirici tarafından bilinen bir veri/mantık hatası olarak işaretlenmiş; güvenlik etkisi yok, raporlanmadı.
* src/modules/braveBATInfo.ts içindeki getCreatorGrowth() fonksiyonu, fonksiyon gövdesinin en başında koşulsuz olarak 'throw new Error(...)' ile hata fırlatıyor (braveBAT.info servisi artık kullanılamıyor); bu satırdan sonraki tüm kod (fetch çağrıları, döngüler) hiçbir zaman çalışmayan ölü koddur. Güvenlik açığı değil, kod temizliği notu.
* Tüm API kimlik bilgileri (COINBASE_API_KEY/SECRET/PASSPHRASE, GEMINI_API_KEY/SECRET, ADS_SERVER_STATS_CREDENTIAL) yalnızca process.env üzerinden okunuyor; sağlanan hiçbir kaynak dosyasında sabit kodlanmış (hardcoded) gerçek bir secret bulunamadı.
* Bu depo, dış kullanıcı isteği almayan, operatör tarafından cron ile tetiklenen bir CLI/derleme betiğidir (sunucu yok, kullanıcı girişi yok); bu nedenle IDOR/BOLA/SSRF gibi klasik web uygulaması zafiyet sınıflarının saldırı yüzeyi bu kod tabanında yapısal olarak çok sınırlı/yoktur.

## 📊 1. HIZLI TRİYAJ KARARI
* **Durum:** `[⚪ TEMİZ - GEÇ]`
* **Not:** Stage 1, 0 aday bulgu üretti; bunlardan hiçbiri Stage 2'nin ≥0 confidence eşiğini geçemedi.

---
_Bu rapor `scripts/bugbounty/dispatch.py` tarafından otomatik üretildi. Hiçbir bulgu GitHub Private Vulnerability Reporting API'sine veya HackerOne API'sine otomatik olarak gönderilmedi — gönderim her zaman insan onayı ve elle yapıştırma gerektirir._
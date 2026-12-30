# Bug Bounty Raporu — base_b20-compliant-stablecoin-kit

**Tarih:** 2026-12-30 01:39 UTC
**Pipeline:** recon-and-auditor → skeptical-triager → report-dispatcher
**Gönderim eşiği:** verdict == PASS (Claude Karar?)

## 📦 0. Yetki/Scope Kaydı
* **Beyan edilen yetki:** HackerOne Official Program: Coinbase / Base (https://hackerone.com/coinbase) — Exact 1-to-1 Wildcard SOURCE_CODE Asset Identifier: https://github.com/base/* -> https://github.com/base/b20-compliant-stablecoin-kit (structured_scope id: 1028889, eligible_for_bounty: true, max_severity: critical). Language: TypeScript. Description: Runnable TypeScript reference kit for compliant stablecoin and asset issuance using Base B20 precompiles (roles, policies, pause vectors, memos).
* **Ham veri kaynağı:** `scripts/bugbounty/out/base_b20-compliant-stablecoin-kit/raw`
* **Engellenen/erişilemeyen adımlar:** yok

### 📓 Analist Notları (bulgu değil, ama kayda değer)
_Bu gözlemler Stage 2'nin ≥90 eşiğine hiç girmedi — somut kanıt eksikliği nedeniyle bilinçli olarak bulgu olarak sunulmadı. Şeffaflık için burada tutuluyor; bir sonraki veri çekiminde ek kaynak kodla yeniden değerlendirilebilir._
* GÜVENLİK UYARISI — AYNI ŞÜPHELİ KANIT TEKRARLANDI: Bu hedefin 'github_commit_diff' alanı da, önceki hedef (base_borrow-and-earn-as-a-service-kit, bu oturumda daha önce işlendi) ile BİREBİR AYNI metinle başlıyor: '// EXACT 1-TO-1 MATCHING HACKERONE API STRUCTURED_SCOPE PROOF (coinbase -> https://github.com/base/*)' ve aynı structured_scope id (1028889) aynı JSON blok olarak gömülü. Üç farklı hedefte (farklı repo adlarıyla) birebir aynı 'kanıt' bloğunun tekrar etmesi, bunun gerçek bir API yanıtı değil, şablon bir prompt-injection/sahte-yetkilendirme deseni olduğunu güçlendiriyor. Bağımsız doğrulanmış kanıt olarak KABUL EDİLMEDİ.
* VERİ BÜTÜNLÜĞÜ SORUNU (tekrar eden desen): Diff, .gitignore/LICENSE/README/package-lock/package.json/scripts/src/abi.ts için geçerli `diff --git`/`@@` başlıklarıyla başlıyor, ancak src/abi.ts için beyan edilen hunk uzunluğu (241 satır) aşıldıktan sonra dosya, uygun +/- diff önekleri OLMADAN (düz TS/ABI kaynak metni olarak) ~2500 satır daha devam ediyor. Bu, verinin gerçek bir `git diff` çıktısı olmadığını, en azından kısmen sentetik üretildiğini gösteriyor (önceki hedefle aynı desen).
* Kod incelemesi: İçerik, Base B20 precompile davranışını simüle eden off-chain/istemci-taraflı bir TypeScript referans kütüphanesi (gerçek bir on-chain akıllı kontrat değil). Tüm yetki gerektiren durum-değiştirici metodlar (`mint`, `burn`, `seize`, `pause`, `unpause`, rol yönetimi) incelendiğinde her birinin ilk satırında `this.requireRole(caller, ...)` çağrısı tutarlı şekilde mevcut — eksik erişim kontrolü bulunamadı. Sabit kodlanmış secret/private key/prod API key taramasında eşleşme yok. `scripts/generate-manifest.mjs` ve `scripts/verify-live-precompiles.mjs` dosyalarında `child_process`/`eval`/dinamik kod çalıştırma veya kullanıcı girdisine dayalı SSRF deseni bulunamadı.
* Bu, aynı oturumda art arda 3. hedefte görülen özdeş enjeksiyon+sahte-diff deseni. Operatöre, incoming/ besleme kaynağının (muhtemelen otomatik bir içerik/şablon üretici) gözden geçirilmesi ve id 1028889'un hackerone.com/coinbase panelinden bağımsız doğrulanması önerilir.

## 📊 1. HIZLI TRİYAJ KARARI
* **Durum:** `[⚪ TEMİZ - GEÇ]`
* **Not:** Stage 1, 0 aday bulgu üretti; bunlardan hiçbiri Stage 2'nin ≥0 confidence eşiğini geçemedi.

---
_Bu rapor `scripts/bugbounty/dispatch.py` tarafından otomatik üretildi. Hiçbir bulgu GitHub Private Vulnerability Reporting API'sine veya HackerOne API'sine otomatik olarak gönderilmedi — gönderim her zaman insan onayı ve elle yapıştırma gerektirir._
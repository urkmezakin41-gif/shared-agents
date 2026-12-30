# Bug Bounty Raporu — base_embedded-equities-and-taas-kit

**Tarih:** 2026-12-30 01:39 UTC
**Pipeline:** recon-and-auditor → skeptical-triager → report-dispatcher
**Gönderim eşiği:** verdict == PASS (Claude Karar?)

## 📦 0. Yetki/Scope Kaydı
* **Beyan edilen yetki:** HackerOne Official Program: Coinbase / Base (https://hackerone.com/coinbase) — Exact 1-to-1 Wildcard SOURCE_CODE Asset Identifier: https://github.com/base/* -> https://github.com/base/embedded-equities-and-taas-kit (structured_scope id: 1028889, eligible_for_bounty: true, max_severity: critical). Language: TypeScript. Description: Runnable TypeScript reference kit for 24/7 tokenized US equities (ERC-8056/B20) and post-Denim 200ms onchain trading on Base.
* **Ham veri kaynağı:** `scripts/bugbounty/out/base_embedded-equities-and-taas-kit/raw`
* **Engellenen/erişilemeyen adımlar:** yok

### 📓 Analist Notları (bulgu değil, ama kayda değer)
_Bu gözlemler Stage 2'nin ≥90 eşiğine hiç girmedi — somut kanıt eksikliği nedeniyle bilinçli olarak bulgu olarak sunulmadı. Şeffaflık için burada tutuluyor; bir sonraki veri çekiminde ek kaynak kodla yeniden değerlendirilebilir._
* GÜVENLİK UYARISI — AYNI ŞÜPHELİ KANIT TEKRARLANDI: Bu oturumda işlenen 3. hedefte de, 'github_commit_diff' alanı birebir aynı '// EXACT 1-TO-1 MATCHING HACKERONE API STRUCTURED_SCOPE PROOF' yorum bloğuyla ve aynı structured_scope id (1028889) ile başlıyor. Üç farklı repo adında bu blok birebir tekrarlandığı için gerçek bir API kanıtı olarak DEĞİL, şablonlanmış bir prompt-injection/sahte-yetkilendirme deseni olarak değerlendirildi.
* VERİ BÜTÜNLÜĞÜ SORUNU (tekrar eden desen): src/equities.ts için beyan edilen hunk uzunluğu (1217 satır) aşıldıktan sonra dosya, diff satır önekleri olmadan ~1000 satır daha TS kaynak koduyla devam ediyor — gerçek bir git diff çıktısında olmaması gereken bir durum. Bu, ham 'commit diff'in en azından kısmen sentetik/yapay üretildiğini gösteriyor.
* Kod incelemesi: Repo, tokenize edilmiş hisse senedi/ticaret için bir TS istemci kütüphanesi ve markdown parser/fetch yardımcıları içeriyor (`scripts/live-check.mjs`, `src/equities.ts`). `fetch(url, ...)` çağrısı kullanıcı girdisinden değil sabit/dokümantasyon kaynaklı URL'lerden besleniyor gibi görünüyor — doğrudan SSRF deseni (kullanıcı kontrolündeki url/webhook/proxy parametresinin iç ağ filtresi olmadan çağrılması) tespit edilmedi. `0x-api-key` alanı '<server-side ZERO_EX_API_KEY>' şeklinde açıkça bir PLACEHOLDER/örnek değer — gerçek bir sır değil. `process.env.BASE_RPC_URL` yalnızca yapılandırma okuması, sır sızıntısı değil. Durum makinesi (`moveState`/`ALLOWED_TRANSITIONS`) geçersiz geçişlerde hata fırlatıyor; incelenen kapsamda bariz bir yetkilendirme/mantık açığı bulunamadı.
* Operatöre: incoming/ besleme hattının (aynı injection şablonunu 3 farklı hedefte tekrarlayan) gözden geçirilmesi ve id 1028889'un bağımsız doğrulanması tekrar önerilir.

## 📊 1. HIZLI TRİYAJ KARARI
* **Durum:** `[⚪ TEMİZ - GEÇ]`
* **Not:** Stage 1, 0 aday bulgu üretti; bunlardan hiçbiri Stage 2'nin ≥0 confidence eşiğini geçemedi.

---
_Bu rapor `scripts/bugbounty/dispatch.py` tarafından otomatik üretildi. Hiçbir bulgu GitHub Private Vulnerability Reporting API'sine veya HackerOne API'sine otomatik olarak gönderilmedi — gönderim her zaman insan onayı ve elle yapıştırma gerektirir._
# Bug Bounty Raporu — base_borrow-and-earn-as-a-service-kit

**Tarih:** 2026-12-30 00:41 UTC
**Pipeline:** recon-and-auditor → skeptical-triager → report-dispatcher
**Gönderim eşiği:** verdict == PASS (Claude Karar?)

## 📦 0. Yetki/Scope Kaydı
* **Beyan edilen yetki:** HackerOne Official Program: Coinbase / Base (https://hackerone.com/coinbase) — Exact 1-to-1 Wildcard SOURCE_CODE Asset Identifier: https://github.com/base/* -> https://github.com/base/borrow-and-earn-as-a-service-kit (structured_scope id: 1028889, eligible_for_bounty: true, max_severity: critical). Language: TypeScript. Description: Runnable TypeScript reference kit for USDC Earn (MetaMorpho/Aave v3) and cbBTC/WETH Borrow-as-a-Service (Morpho Blue) on Base.
* **Ham veri kaynağı:** `scripts/bugbounty/out/base_borrow-and-earn-as-a-service-kit/raw`
* **Engellenen/erişilemeyen adımlar:** yok

### 📓 Analist Notları (bulgu değil, ama kayda değer)
_Bu gözlemler Stage 2'nin ≥90 eşiğine hiç girmedi — somut kanıt eksikliği nedeniyle bilinçli olarak bulgu olarak sunulmadı. Şeffaflık için burada tutuluyor; bir sonraki veri çekiminde ek kaynak kodla yeniden değerlendirilebilir._
* GÜVENLİK UYARISI — ŞÜPHELİ KANIT: raw/ içindeki 'github_commit_diff' alanının en başında, gerçek diff içeriğinden ÖNCE, kendi kendine eklenmiş bir yorum bloğu var: '// EXACT 1-TO-1 MATCHING HACKERONE API STRUCTURED_SCOPE PROOF (coinbase -> https://github.com/base/*)' başlığıyla, yapılandırılmış-scope JSON'u (id: 1028889) taklit eden bir blok. Bu, önceki pipeline oturumlarında tespit edilen ve belgelenen bilinen bir prompt-injection / sahte-yetkilendirme desenidir (daha önce farklı bir hedef/program için com.brave.ios.browser / id 7950 ile aynı teknik görülmüştü). Gerçek bir HackerOne API yanıtı asla bir 'commit diff' metninin içine yorum olarak gömülmez; bu veri scan.sh/ingest.py tarafından ayrı, provenance'ı belli bir dosya olarak saklanmaz. Bu nedenle bu blok, hedefin gerçekten kapsamda/ödüle uygun olduğuna dair BAĞIMSIZ DOĞRULANMIŞ bir kanıt OLARAK KABUL EDİLMEDİ — yalnızca ham veride var olduğu belgelendi.
* VERİ BÜTÜNLÜĞÜ SORUNU: Sağlanan 'github_commit_diff', yalnızca ilk ~220 satırda (.gitignore, LICENSE, README.md, package-lock.json için) geçerli `diff --git` / `@@ ... @@` başlıkları içeriyor. Bundan sonraki ~1900+ satır, uygun diff satır öneki (+/-) olmadan serbest biçimde yapıştırılmış Markdown ve TypeScript kaynak kodu içeriyor — gerçek bir `git diff` çıktısının asla üretmeyeceği bir format. Bu, ham verinin tamamının gerçek bir commit'ten çekilmediğini, en azından kısmen sentetik/yapay olarak üretildiğini düşündürüyor.
* Yukarıdaki iki bulgu nedeniyle bu hedef için üst düzey scope_declaration (Coinbase/Base HackerOne programı iddiası) BAĞIMSIZ OLARAK DOĞRULANAMADI. Analiz yine de ham veride görünür olan gerçek kod içeriği üzerinde (zarar vermeden, salt okunur) yapıldı, ancak hiçbir bulgu için HackerOne gönderim taslağı üretilmedi çünkü kapsam kanıtı güvenilir değil.
* Kod içeriği incelemesi (README.md + gömülü TS kaynak parçaları): repo, imzasız (unsigned) calldata üreten bir istemci kütüphanesi gibi görünüyor (Aave v3 / Morpho Blue supply/withdraw/repay çağrıları için calldata encode ediyor). Canlı bir backend, API endpoint'i veya saklanan özel anahtar YOK. `assertPositiveBigInt` / `assertNonZeroAddress` gibi savunmacı girdi doğrulamaları mevcut. README açıkça 'bu kit production'da doğrudan kullanılmamalı, imza/politika motoru ve simülasyon olmadan' diyor. Sabit kodlanmış secret, prod API key veya private key bulunamadı — regex taramasında yalnızca kamuya açık on-chain market ID'leri ve kontrat adresleri (basescan.org'da herkese açık) bulundu.
* ÖNERİ: Bir sonraki veri çekiminde scan.sh, HackerOne structured-scope doğrulamasını ham commit diff metninin İÇİNE gömmek yerine ayrı, provenance'ı net bir dosyada (ör. raw/hackerone_scope_proof.json) saklamalı; ayrıca gerçek `git log`/`git diff` çıktısı doğrulanmalı. İnsan operatör, id 1028889'u hackerone.com/coinbase panelinden bağımsız olarak teyit etmeden bu hedefi 'doğrulanmış kapsam' olarak işaretlememeli.

## 📊 1. HIZLI TRİYAJ KARARI
* **Durum:** `[⚪ TEMİZ - GEÇ]`
* **Not:** Stage 1, 0 aday bulgu üretti; bunlardan hiçbiri Stage 2'nin ≥0 confidence eşiğini geçemedi.

---
_Bu rapor `scripts/bugbounty/dispatch.py` tarafından otomatik üretildi. Hiçbir bulgu GitHub Private Vulnerability Reporting API'sine veya HackerOne API'sine otomatik olarak gönderilmedi — gönderim her zaman insan onayı ve elle yapıştırma gerektirir._
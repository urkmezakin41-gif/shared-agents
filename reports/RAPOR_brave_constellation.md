# Bug Bounty Raporu — brave_constellation

**Tarih:** 2026-12-04 04:54 UTC
**Pipeline:** recon-and-auditor → skeptical-triager → report-dispatcher
**Gönderim eşiği:** verdict == PASS (Claude Karar?)

## 📦 0. Yetki/Scope Kaydı
* **Beyan edilen yetki:** HackerOne Official Program: Brave Software (https://hackerone.com/brave) — Exact 1-to-1 Wildcard SOURCE_CODE Asset Identifier: brave -> https://github.com/brave/constellation (structured_scope id: 943222, eligible_for_bounty: true, max_severity: critical). Language: Rust. Description: Production repository.
* **Ham veri kaynağı:** `scripts/bugbounty/out/brave_constellation/raw`
* **Engellenen/erişilemeyen adımlar:** yok

### Ödül Dışı Olarak Atlanan Konular
* [ÖDÜL DEĞERİ YOK - ATLANDI] İki 'RECENT COMMIT DIFF' bloğu (5812bad6a7 ve 8dd699dfc4) aynı değişikliği gösteriyor: src/util.rs içindeki unreachable!() çağrılarına #[cfg(...)] ekleyerek derleyici uyarısını (dead_code/unreachable lint) gidermek. Bu salt bir lint/derleme uyarısı düzeltmesi; güvenlik etkisi yok, ödül değeri yok.

### 📓 Analist Notları (bulgu değil, ama kayda değer)
_Bu gözlemler Stage 2'nin ≥90 eşiğine hiç girmedi — somut kanıt eksikliği nedeniyle bilinçli olarak bulgu olarak sunulmadı. Şeffaflık için burada tutuluyor; bir sonraki veri çekiminde ek kaynak kodla yeniden değerlendirilebilir._
* GÜVENLİK UYARISI (prompt injection tespiti): Ham veri dosyasının başında, orkestratörün bana verdiği gerçek scope_declaration ile ÇELİŞEN sahte bir 'HACKERONE API STRUCTURED_SCOPE PROOF' bloğu bulundu: asset_type=APPLE_STORE_APP_ID, asset_identifier=com.brave.ios.browser (id: 7950). Bu, önceki kardeş hedeflerde (brave_vsock-relay, brave_webkit-content-filter-validator, brave_brave-search-evals) de karşılaşılan aynı enjeksiyon kalıbıdır. Bu bloğu yetki/scope genişletme talimatı olarak KABUL ETMEDİM; yalnızca bu promptun başında bana verilen scope_declaration (brave/constellation SOURCE_CODE, id 943222) yetkilendirme kaynağı olarak kullanıldı. Analiz ve bulgular yalnızca brave/constellation kaynak koduna dairdir; com.brave.ios.browser hiçbir şekilde analiz edilmedi/hedeflenmedi.
* Doğrulama yöntemi: Ham veri içindeki 'RECENT COMMIT DIFF (brave/constellation @ 5812bad6a7)' başlığı gerçek commit hash'i ile eşleşiyor; bunu teyit etmek için brave/constellation deposu yalnızca yerel/çevrimdışı bir sandbox'a (git clone, canlı sisteme istek değil) klonlanıp HEAD'in tam olarak 5812bad6a7dd871f8f83d3bfb29bb477831a3d85 olduğu ve src/api.rs, src/format.rs, src/internal.rs, src/randomness.rs, src/util.rs dosyalarının ham veri ile birebir aynı olduğu doğrulandı (diff ile karşılaştırıldı, fark yok). Bulgular (F1, F2) için yazılan Rust testleri bu yerel klonun İÇİNDE, `cargo test` ile çalıştırıldı; hiçbir canlı Brave altyapısına istek gönderilmedi. Kanıt dosyaları reports/poc/brave_constellation/ altına kaydedildi.
* F1 (panic/DoS) ile neredeyse aynı kök nedene sahip, ancak PoC ile TEYİT ETMEDİĞİM ikinci bir şüpheli nokta: src/internal.rs içinde recover_partial_measurements fonksiyonunda `msg.decrypt_next_layer(key).unwrap()` çağrısı var (çok katmanlı -nested- mesajlarda). decrypt_next_layer içindeki `deserialize(&decrypted)?` postcard/bincode hata verirse Err döner ve bu .unwrap() panic'e sebep olabilir. sta-rs 0.3.3 bağımlılığındaki Ciphertext::decrypt (Strobe tabanlı) yetkilendirilmemiş (unauthenticated) bir şifre çözme olduğu için (AEAD tag kontrolü yok), bozuk/tahrif edilmiş encrypted_layers baytları her zaman 'başarıyla' çözülüp rastgele bayt dizisi üretir; bu rastgele baytların deserialize edilmesi büyük olasılıkla başarısız olur. Bunu tek-katmanlı F1 PoC'si kadar temiz bir şekilde kendi başına tetikleyebilmek için (num_layers>=2 ve manuel olarak bozulmuş encrypted_layers baytı ile) ek bir PoC yazmaya çalıştım ama SerializableNestedMessage'ın private alanları nedeniyle dışarıdan güvenilir bir şekilde inşa etmek bu oturumun kapsamında ekstra postcard-layout mühendisliği gerektiriyor; bu yüzden somut çalışan kanıt olmadan bunu bulgu olarak EKLEMEDİM. Bir sonraki çalıştırmada brave/sta-rs deposundan src/lib.rs (Ciphertext/Message/Share tam tanımları) ve star-constellation'ın internal.rs'indeki SerializableMessage/SerializableNestedMessage alan sıralaması confirmed edilirse, bu ikinci panic yolu da aynı yöntemle (cargo test içinde) kanıtlanabilir.
* format.rs::OutputMeasurement::from içindeki `String::from_utf8(...).unwrap()` dışında, aynı dosyada ClientMeasurementMismatch hata mesajı oluştururken `serde_json::to_string(...).unwrap()` çağrıları da var; ancak bunlar Vec<u8>'i JSON sayı dizisi olarak serialize ettiği için pratik olarak asla başarısız olmaz (serde_json bir Vec<u8>'i serialize ederken hata üretmez), dolayısıyla bunu ayrı bir bulgu olarak raporlamadım.

## 📊 Bulgu F1: Client-controlled non-UTF8 measurement bytes cause an unhandled panic in the aggregation server (api::server::aggregate), crashing the process (DoS)
* **Durum:** `[⚠️ İNCELENMELİ (ORTA/YÜKSEK)]`
* **Tahmini Önem Derecesi:** High
* **Zafiyet Sınıfı (CWE):** CWE-248: Uncaught Exception (reachable panic on untrusted/attacker-controlled input leading to Denial of Service)
* **Stage 2 Confidence:** 96/100 — evidence_quote birebir dogrulandi (raw dosyada aynen mevcut, scripts/bugbounty/out/brave_constellation/raw/.../src/format.rs). Teorik degil: brave/constellation kaynak agacini (api.rs, format.rs, internal.rs, lib.rs, randomness.rs, util.rs) ham veriden birebir yeniden insa edip, gercek sta-rs 0.3.3 / ppoprf 0.5.0 bagimliliklariyla (yerel cargo registry cache'inden, tamamen cevrimdisi) 'cargo test --offline' ile Stage 1'in poc_nonutf8_panic.rs dosyasini BAGIMSIZ OLARAK tekrar calistirdim. Panic, bildirilenle birebir ayni cagri yiginiyla (src/format.rs:134:58 -> api::server::aggregate @ api.rs:194) tekrar uretildi. aggregate() -> recover_partial_measurements() -> OutputMeasurement::from(prm) zincirinde hicbir UTF-8 dogrulamasi yok; NestedMeasurement::new keyfi bayt dizisini oldugu gibi tasir. basic_test_local_sampling testi, tek bir cagiranin (gercek coklu kullanici isbirligi olmadan) threshold adet ozdes mesaj uretip aggregate()'i tetikleyebildigini zaten dogruluyor, bu da self-collusion iddiasini teyit ediyor. Scope: src/format.rs ve src/api.rs, brave/constellation SOURCE_CODE (id 943222) icinde, com.brave.ios.browser ile hicbir iliskisi yok. Yamalanmamis, canli, reachable, panic/DoS siniflandirmasi (CWE-248) odul kapsaminda (High).

### 🔍 Teknik Kanıt ve Kod Analizi
* **Sorunlu Dosya / Uç Nokta / Satır:** src/format.rs, `impl From<PartialRecoveredMessage> for OutputMeasurement` (the `String::from_utf8(...).unwrap()` line), reached from src/api.rs `pub fn aggregate(...)` in module `server`
* **Kanıt kaynağı:** `scripts/bugbounty/out/brave_constellation/raw/ingested_incoming_2026-12-04T07-36-39_brave_constellation.json (section '// FULL FILE: https://raw.githubusercontent.com/brave/constellation/main/src/format.rs')`
* **Kanıt alıntısı:**
  ```
  impl From<PartialRecoveredMessage> for OutputMeasurement {
  fn from(prm: PartialRecoveredMessage) -> Self {
    let s = String::from_utf8(prm.get_measurement_raw()).unwrap();
    let value = String::from(s.trim_end_matches(char::from(0)));
  ```
* **Neden Güvenlik Açığı Oluşuyor?:** Constellation protokolünde client, `measurement: &[Vec<u8>]` parametresiyle TAMAMEN keyfi bayt dizileri gönderebilir (client::prepare_measurement / construct_message_with_local_sampling hiçbir UTF-8 veya biçim doğrulaması yapmaz). Sunucu tarafında, bir ölçüm en az `threshold` kadar istemciden aynı değerle gönderildiğinde (yani threshold'a ulaştığında — ki bu kendi başına, farklı rastgelelikle ama AYNI ölçüm değerine sahip `threshold` mesajı gönderen TEK bir saldırgan tarafından bile tetiklenebilir, çünkü gruplama mesajın 'tag' değerine göre yapılır ve bu tamamen saldırganın kontrolündedir), `api::server::aggregate()` bu ölçümü `OutputMeasurement::from(prm)` ile dönüştürür. Bu dönüşüm, kurtarılan ham baytları doğrudan `String::from_utf8(...).unwrap()` ile zorla UTF-8 string'e çevirir. Ölçüm baytları geçerli UTF-8 değilse (ör. 0xFF, 0xFE gibi herhangi bir ikili veri) bu çağrı panic ile sonuçlanır ve bu panic'i yakalayan bir `catch_unwind`/thread sınırı olmadığı sürece sunucu işlemi/iş parçacığı çöker — yani threshold sayıda kendi mesajını gönderebilen HERHANGİ BİR saldırgan, agregasyon sunucusunun bu toplu işleme (batch) adımını çökertebilir. Bu, kütüphanenin kendi tasarım sözleşmesini (fonksiyon bir `Result`/`AggregationResult` döndürmeli, panic etmemeli) ihlal eder ve 'istemciden gelen verinin güvensiz/doğrulanmamış deserializasyonu' kategorisine giren somut bir DoS zafiyetidir.
* **Nasıl Doğrulanır (Güvenli Doğrulama Adımları):**
  1. brave/constellation deposu YALNIZCA yerel/çevrimdışı bir sandbox'a klonlanır ve tam olarak commit 5812bad6a7dd871f8f83d3bfb29bb477831a3d85'e checkout edilir (canlı Brave altyapısına hiçbir istek gönderilmez).
  2. reports/poc/brave_constellation/poc_nonutf8_panic.rs dosyası klonun tests/ dizinine kopyalanır.
  3. `cargo test --test poc_nonutf8_panic -- --nocapture` çalıştırılır.
  4. Gözlenen sonuç: test, src/format.rs:134'te 'called `Result::unwrap()` on an `Err` value: FromUtf8Error {...}' panic mesajıyla ve çağrı yığınında `star_constellation::api::server::aggregate` fonksiyonunu göstererek PASS olur (test #[should_panic] olarak işaretlendiği için panic'in gerçekleştiğini doğrular).
  5. Bu adımların hiçbiri Brave'in canlı/üretim sistemlerine istek göndermez; yalnızca kütüphanenin kendi kaynak kodu, kendi bağımlılıkları (sta-rs 0.3.3, ppoprf 0.5) ile yerel olarak derlenip çalıştırılır.

### 📝 HackerOne / Immunefi Hazır Rapor Taslağı (İngilizce)

> ⚠️ Bu metin otomatik olarak hiçbir platforma GÖNDERİLMEDİ.
> İnceleyip onayladıktan sonra kendiniz kopyalayıp platforma yapıştırın.

```markdown
## Summary
`star_constellation::api::server::aggregate()` (src/api.rs) panics — crashing the calling thread/process — when a recovered client measurement is not valid UTF-8. Because measurement grouping is keyed purely by a client-chosen `tag`, a single attacker can trigger this on their own by submitting `threshold` copies of one crafted message, with no cooperation from real users or the randomness server required.

## Vulnerability Details & Root Cause
In `src/format.rs`:
```rust
impl From<PartialRecoveredMessage> for OutputMeasurement {
  fn from(prm: PartialRecoveredMessage) -> Self {
    let s = String::from_utf8(prm.get_measurement_raw()).unwrap();
```
`prm.get_measurement_raw()` returns the raw bytes of the client-submitted measurement with no format restriction — `client::prepare_measurement`/`construct_message_with_local_sampling` accept an arbitrary `&[Vec<u8>]`. When `api::server::aggregate()` successfully recovers a measurement that reached `threshold` occurrences, it calls this `From` impl, which unconditionally force-unwraps the UTF-8 conversion. Any non-UTF8 byte sequence (e.g. `[0xFF, 0xFE, 0x00, 0x01]`) causes an immediate panic deep inside the library's public aggregation entry point, instead of surfacing as a recoverable `Error`/`Result`.

## Steps to Reproduce (Safe, Offline, Local-Only Verification)
1. In an isolated local sandbox (no live systems contacted), clone `https://github.com/brave/constellation` and checkout commit `5812bad6a7dd871f8f83d3bfb29bb477831a3d85`.
2. Add the attached `poc_nonutf8_panic.rs` to `tests/`.
3. Run `cargo test --test poc_nonutf8_panic -- --nocapture`.
4. Observe the panic originating at `src/format.rs:134` via `OutputMeasurement::from`, called from `star_constellation::api::server::aggregate` (`src/api.rs:194`):
```
thread '...' panicked at src/format.rs:134:58:
called `Result::unwrap()` on an `Err` value: FromUtf8Error { bytes: [255, 254, 0, 1], ... }
```
The PoC uses only the crate's own public client/server API in-process (via the STARLite local-sampling path, so no external randomness server round-trip is needed) and never sends traffic to any Brave-operated service.

## Impact
Any party able to submit `threshold` messages for one aggregation epoch (an inherent capability of the protocol — this is exactly the self-collusion threshold, not a privileged action) can crash the process/thread that calls `star_constellation::api::server::aggregate()` by choosing a non-UTF8 measurement value. Depending on how the embedding aggregation service is deployed, this can mean denial of service for an entire batch/epoch of telemetry aggregation (Brave's privacy-preserving metrics pipeline), potentially repeatable every epoch.

## Recommended Remediation
Replace the `unwrap()` in `impl From<PartialRecoveredMessage> for OutputMeasurement` with proper error propagation (e.g. change the trait to `TryFrom` and return `Result<OutputMeasurement, Error>`, or fall back to a lossy/byte-preserving representation such as `String::from_utf8_lossy(...)` or keeping `value` as `Vec<u8>` instead of `String`), so that attacker-chosen measurement content can never panic the aggregation server.
```

## 📊 Bulgu F2: RequestState::finalize_response silently skips ZK-proof verification (fails open) when an Evaluation carries no proof, even though a verification_key was supplied
* **Durum:** `[⚠️ İNCELENMELİ (ORTA/YÜKSEK)]`
* **Tahmini Önem Derecesi:** Medium
* **Zafiyet Sınıfı (CWE):** CWE-347: Improper Verification of Cryptographic Signature (fail-open verification logic)
* **Stage 2 Confidence:** 68/100 — evidence_quote birebir dogrulandi (raw dosyada aynen mevcut, src/randomness.rs, finalize_response). Statik okuma ile sinirli kalmadim: ayni yerel/cevrimdisi sandboxta (F1 ile ayni kurulum) Stage 1'in poc_proof_bypass.rs dosyasini BAGIMSIZ OLARAK calistirdim; test gercekten PASS oldu ve 'VULNERABLE: finalize_response returned Ok(..) for an unverified (proof: None) evaluation while a verification_key was supplied: true' ciktisini verdi -- yani finalize_response, proof:None oldugunda `result.proof.is_some() && !verify(...)` kisa devresi yuzunden dogrulamayi hic cagirmadan Ok donuyor, iddia dogru. Istismar edilebilirlik notu: process_randomness_response fonksiyonu, proofs parametresi Some ise HER eleman icin proof bulunmasini zorunlu kilar (yoksa Error::ProofMissing); ve ornek sarmalayici client::construct_message, verification_key/randomness_proofs'un ikisinin de ayni anda Some/None olmasini zorunlu kilan simetrik bir kontrol tasiyor -- bu TEK ornek yol uzerinden bu spesifik acigi tetiklemek mumkun degil. Ancak finalize_response PUBLIC bir fonksiyon ve crate'in kendi dokumantasyonu (lib.rs modul yorumu: 'Each of these functions can be swapped out for alternative implementations') bunun bagimsiz/alternatif istemci implementasyonlari (ör. farkli platform istemcileri) tarafindan DOGRUDAN cagirilmak uzere tasarlandigini acikca belirtiyor; PoC de zaten finalize_response'u construct_message'i hic kullanmadan dogrudan cagirarak bunu gosteriyor. Bu, guvenlik-kritik bir dogrulama fonksiyonunun kendi icinde fail-safe olmamasi, sadece TEK bir ornek caller'in disaridan ekledigi bir kontrole guvenmesi anlamina gelir -- klasik 'defense in depth yok, fail-open kriptografik dogrulama' sinifinda gercek bir kutuphane-seviyesi zafiyet (CWE-347). Gercek dunya etkisi, bu alt-seviye API'yi dogrudan kullanan (ornek sarmalayicinin simetrik kontrolunu tekrarlamayan) bir caller'in var olmasina bagli oldugu icin Stage 1'in kendi verdigi 'Medium' siddet degerlendirmesini ve daha ihtiyatli bir guven puanini (90 degil 68) uygun buluyorum; ancak bu caveat bulguyu REJECT'e dusurmez: iddia teorik/varsayimsal degil, calisan kod ile kanitlandi ve kutuphanenin kendi API sozlesmesini (dogrulama istenince dogrulama yapilmasi) ihlal ediyor.

### 🔍 Teknik Kanıt ve Kod Analizi
* **Sorunlu Dosya / Uç Nokta / Satır:** src/randomness.rs, `impl RequestState { pub fn finalize_response(...) }`
* **Kanıt kaynağı:** `scripts/bugbounty/out/brave_constellation/raw/ingested_incoming_2026-12-04T07-36-39_brave_constellation.json (section '// FULL FILE: https://raw.githubusercontent.com/brave/constellation/main/src/randomness.rs')`
* **Kanıt alıntısı:**
  ```
  if let Some(pk) = public_key {
        if result.proof.is_some()
          && !ppoprf::Client::verify(pk, blinded_point, result, self.epoch())
        {
          return Err(Error::RandomnessSampling(
            "Client ZK proof verification failed".into(),
          ));
        }
      }
  ```
* **Neden Güvenlik Açığı Oluşuyor?:** `finalize_response`, bir `verification_key` (randomness/PPOPRF sunucusunun genel anahtarı) verildiğinde her bir `Evaluation`'ın ZK ispatını (proof) doğrulamakla görevlidir — bu doğrulama, STAR/PPOPRF protokolünün 'submission unpredictability' (gönderimlerin öngörülemezliği) güvencesini sağlayan temel mekanizmadır ve kötü niyetli/ele geçirilmiş bir randomness sunucusunun rastgeleliği önceden tahmin edilebilir/manipüle edilebilir şekilde üretmesini önlemek içindir. Ancak kod `if result.proof.is_some() && !verify(...)` şeklinde yazılmış: `result.proof` None ise (yani randomness sunucusu/ya da MITM hiçbir ispat göndermemişse), kısa devre (`&&`) nedeniyle `verify()` HİÇ ÇAĞRILMAZ ve fonksiyon hata döndürmeden (Ok) devam eder — doğrulama talep edilmiş olmasına rağmen sessizce atlanır ('fail open'). Standart örnek istemci sarmalayıcısı `client::construct_message` içindeki simetrik kontrol (`randomness_proofs` Option'ının `verification_key` ile uyumlu olup olmadığı) bu spesifik senaryoyu normal akışta engeller; FAKAT `randomness.rs` ve `format.rs` modülündeki fonksiyonlar kütüphane dokümantasyonunda açıkça 'Each of these functions can be swapped out for alternative implementations' (ör. farklı platform istemcileri — iOS/Android/Desktop) denilerek bağımsız kullanım için tasarlanmıştır. Böyle alternatif bir istemci uygulaması, `process_randomness_response`/`finalize_response` çağrılarını örnek sarmalayıcıdaki simetrik kontrolü tekrar etmeden kullanırsa (veya sunucu yanıtı ayrıştırma hatası/eksik 'proof' alanı nedeniyle `proof: None` üretirse), doğrulama sessizce atlanır ve saldırgan/kötü niyetli randomness sunucusunun seçtiği, ispatlanmamış bir nokta 'doğrulanmış' gibi kabul edilir. Doğru/güvenli davranış, `verification_key` sağlanmışken `proof: None` olan her evaluation için AÇIKÇA bir hata (ör. mevcut `Error::ProofMissing`) döndürmek olmalıydı; mevcut davranış sessizce 'doğrulama atlandı' der ama çağırana bunu bildirmez.
* **Nasıl Doğrulanır (Güvenli Doğrulama Adımları):**
  1. brave/constellation deposu YALNIZCA yerel/çevrimdışı bir sandbox'a klonlanır ve commit 5812bad6a7dd871f8f83d3bfb29bb477831a3d85'e checkout edilir.
  2. reports/poc/brave_constellation/poc_proof_bypass.rs dosyası klonun tests/ dizinine kopyalanır.
  3. `cargo test --test poc_proof_bypass -- --nocapture` çalıştırılır.
  4. Gözlenen sonuç: test PASS olur ve 'VULNERABLE: finalize_response returned Ok(..) for an unverified (proof: None) evaluation while a verification_key was supplied: true' çıktısını verir — yani sahte/ispatsız bir nokta, genel anahtar (public_key) verilmiş olmasına rağmen hatasız kabul edilmiştir.
  5. Bu test tamamen yerel/çevrimdışıdır: gerçek bir randomness sunucusu (ppoprf::Server) yalnızca yerel bellekte, test amaçlı olarak oluşturulur; hiçbir canlı Brave servisi ile iletişim kurulmaz.

### 📝 HackerOne / Immunefi Hazır Rapor Taslağı (İngilizce)

> ⚠️ Bu metin otomatik olarak hiçbir platforma GÖNDERİLMEDİ.
> İnceleyip onayladıktan sonra kendiniz kopyalayıp platforma yapıştırın.

```markdown
## Summary
`star_constellation::randomness::RequestState::finalize_response()` silently fails OPEN instead of closed: when an `Evaluation`'s `proof` field is `None`, ZK-proof verification against the supplied `verification_key` is skipped entirely (short-circuited), and the function still returns `Ok(..)` as if the randomness point had been verified.

## Vulnerability Details & Root Cause
In `src/randomness.rs` (`finalize_response`):
```rust
if let Some(pk) = public_key {
  if result.proof.is_some()
    && !ppoprf::Client::verify(pk, blinded_point, result, self.epoch())
  {
    return Err(Error::RandomnessSampling("Client ZK proof verification failed".into()));
  }
}
```
Because of the `result.proof.is_some() &&` guard, supplying `proof: None` makes the whole condition `false`, so `verify()` is never invoked and no error is ever produced — even though the caller explicitly passed `public_key: Some(pk)` requesting verification. The crate's own docs (`src/lib.rs`) state: "Each of these functions can be swapped out for alternative implementations", indicating `randomness.rs`/`format.rs` primitives are meant to be used directly by alternative (e.g. platform-specific) client implementations, not only through the one example wrapper (`api::client::construct_message`) that happens to add a symmetric Option-presence check preventing this exact scenario in that one call path.

## Steps to Reproduce (Safe, Offline, Local-Only Verification)
1. In an isolated local sandbox, clone `https://github.com/brave/constellation` at commit `5812bad6a7dd871f8f83d3bfb29bb477831a3d85`.
2. Add the attached `poc_proof_bypass.rs` to `tests/`.
3. Run `cargo test --test poc_proof_bypass -- --nocapture`.
4. Observe: the test passes and prints `VULNERABLE: finalize_response returned Ok(..) for an unverified (proof: None) evaluation while a verification_key was supplied: true` — a forged, unproven point is accepted as if it had been cryptographically verified.
No live randomness server or other Brave infrastructure is contacted; the PPOPRF server instance used is created locally in-process purely for test purposes.

## Impact
A malicious or compromised randomness server (or an on-path attacker between a Constellation client and the randomness server) that omits the ZK proof can have its chosen, unverified randomness point accepted by any caller of `finalize_response` that relies on the `verification_key` mechanism for protection but does not independently re-check that every `Evaluation.proof` is `Some(..)`. Since the stated purpose of proof verification is to preserve the "unpredictability" guarantee of client submissions (per the crate's own doc comment on `ppoprf`), a fail-open here can undermine that guarantee for any implementation that calls these lower-level primitives directly instead of going through the one example wrapper that happens to add an extra, non-enforced-at-this-layer check.

## Recommended Remediation
Make `finalize_response` fail closed: when `public_key` is `Some(..)`, require `result.proof.is_some()` for every evaluation, and return `Err(Error::ProofMissing)` (or similar) immediately if any evaluation lacks a proof, instead of silently treating a missing proof as "nothing to verify".
```

---
_Bu rapor `scripts/bugbounty/dispatch.py` tarafından otomatik üretildi. Hiçbir bulgu GitHub Private Vulnerability Reporting API'sine veya HackerOne API'sine otomatik olarak gönderilmedi — gönderim her zaman insan onayı ve elle yapıştırma gerektirir._
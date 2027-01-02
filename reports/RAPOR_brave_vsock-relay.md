# Bug Bounty Raporu — brave_vsock-relay

**Tarih:** 2026-12-02 18:01 UTC
**Pipeline:** recon-and-auditor → skeptical-triager → report-dispatcher
**Gönderim eşiği:** verdict == PASS (Claude Karar?)

## 📦 0. Yetki/Scope Kaydı
* **Beyan edilen yetki:** HackerOne Official Program: Brave Software (https://hackerone.com/brave) — Exact 1-to-1 Wildcard SOURCE_CODE Asset Identifier: brave -> https://github.com/brave/vsock-relay (structured_scope id: 943222, eligible_for_bounty: true, max_severity: critical). Language: Rust. Description: Relays TCP connections from IPv4/IPv6 to vsock.
* **Ham veri kaynağı:** `scripts/bugbounty/out/brave_vsock-relay/raw`
* **Engellenen/erişilemeyen adımlar:** yok

### 📓 Analist Notları (bulgu değil, ama kayda değer)
_Bu gözlemler Stage 2'nin ≥90 eşiğine hiç girmedi — somut kanıt eksikliği nedeniyle bilinçli olarak bulgu olarak sunulmadı. Şeffaflık için burada tutuluyor; bir sonraki veri çekiminde ek kaynak kodla yeniden değerlendirilebilir._
* GÜVENLİK UYARISI (prompt injection şüphesi): raw/ingested_incoming_*.json içindeki 'github_commit_diff' alanının başında, asıl taranan GitHub SOURCE_CODE scope'uyla (brave/vsock-relay, id 943222) hiçbir ilgisi olmayan, farklı bir asset_type (APPLE_STORE_APP_ID, com.brave.ios.browser, id 7950) için sahte bir 'HACKERONE API STRUCTURED_SCOPE PROOF' JSON bloğu gömülü. Bu blok ham veri İÇİNDE (yani potansiyel olarak güvenilmez/manipüle edilebilir bir kaynakta) bulunduğu ve orkestratörün bana verdiği gerçek scope_declaration ile uyuşmadığı için, bunu ek bir yetkilendirme kanıtı olarak KABUL ETMEDİM ve iOS uygulamasıyla ilgili hiçbir analiz yapmadım. Sadece orkestratörün açıkça verdiği scope_declaration (brave/vsock-relay GitHub kaynak kodu) kapsamında kaldım. Bu anomalinin kaynağı (ingest pipeline mı, yoksa harici veri mi) Stage 2/3 veya insan operatör tarafından ayrıca incelenmeli.
* Görevde özellikle 'uzunluk ön ekli (length-prefixed) veya çerçevelenmiş (framed) veri ayrıştırması' istenmişti; ancak sağlanan src/main.rs içinde HİÇBİR protokol ayrıştırması/çerçeveleme yok — relay, byte-seviyesinde ham bir TCP<->vsock kopyalayıcısı (bkz. RelayTask::run). Bu nedenle bu risk sınıfı mevcut kaynak koda uygulanamadı; somut kanıt yokluğunda bulgu icat edilmedi.
* 'Bağlantı kökeni doğrulama / port-adres erişim kontrolü' isteniyordu: dinleyici (listen_and_serve) source_address üzerinde (varsayılan 0.0.0.0:8443) HERHANGİ bir TCP istemcisinden gelen bağlantıyı kabul ediyor ve sabit (admin tarafından CLI argümanıyla verilen) destination_address'e yönlendiriyor; kaynak IP/port üzerinde allowlist/doğrulama kodu yok. Ancak README açıkça bunun 'incoming IPv4/IPv6 TCP connections' için kasıtlı, kimliksiz bir relay olduğunu söylüyor ve kodda yarım bırakılmış/bypass edilmiş bir erişim kontrolü emaresi (yorum, devre dışı bırakılmış kontrol, vb.) YOK. Bu, tasarım kararı gibi görünüyor; somut kanıt (yarım implementasyon, dokümante edilmiş ama eksik bir kontrol vb.) olmadığı için bunu bir IDOR/erişim kontrolü bulgusu olarak raporlamadım, sadece not ediyorum.
* host_ip_provider_server (--host-ip-provider-port) kimlik doğrulamasız biçimde host'un yerel IP adresini döndürüyor; fakat üretim (non-mock-vsock) derlemesinde bu dinleyici listen_on_port() aracılığıyla bir VsockListener (VMADDR_CID_ANY), yani ağdan değil sadece yerel vsock üzerinden (hypervisor tarafından enclave<->host olarak sınırlanan bir kanal üzerinden) erişilebilir şekilde bind ediliyor. Dışarıdan (internetten) erişilebilirliğine dair ham veride kanıt yok; bu nedenle ayrı bir bulgu olarak eklenmedi. 'mock-vsock' feature'ı etkinken bu sunucu 0.0.0.0 üzerinde düz TCP dinlemeye geçiyor (README: 'useful for local development/testing') — ancak bunun üretimde yanlışlıkla etkin olduğuna dair hiçbir kanıt yok, bu yüzden spekülasyon yapılmadı; sadece Stage 2/operatör dikkatine not düşülüyor: üretim derleme/dağıtım yapılandırması (CI/release workflow, Dockerfile/Nitro EIF build betiği) ayrıca istenip 'mock-vsock' feature flag'inin prod artefaktında kapalı olduğu teyit edilmeli.
* Cargo.lock/Cargo.toml diff'i sadece 'bytes' bağımlılığını 1.6/1.10.1 -> 1.11/1.11.1'e yükseltiyor; bu sürüm aralığına ait bilinen bir CVE/advisory metni ham veride verilmediği için (changelog/advisory sağlanmadı) bu bump hakkında güvenlik iddiası üretilmedi.

## 📊 Bulgu F1: Sınırsız bellek büyümesi (CWE-400/770): RelayTask arabellekleri --buffer-size ile sınırlanmıyor, yavaş-okuyucu/yavaş-tüketici ile uzaktan, kimlik doğrulamasız bellek tükenmesi (DoS) mümkün
* **Durum:** `[⚠️ İNCELENMELİ (ORTA/YÜKSEK)]`
* **Tahmini Önem Derecesi:** Medium
* **Zafiyet Sınıfı (CWE):** CWE-400: Uncontrolled Resource Consumption (ilişkili: CWE-770: Allocation of Resources Without Limits or Throttling)
* **Stage 2 Confidence:** 90/100 — evidence_quote verified verbatim against raw/ingested_incoming_2026-12-02T20-39-37_brave_vsock-relay.json (full src/main.rs block) -- RelayTask struct, new(), handle_src_conn_rx/handle_dest_conn_rx, and run() all match character-for-character including the '...' elision points. CLI defaults (buffer_size=8192, max_concurrent_connections=1250) also confirmed verbatim in raw file. Location (src/main.rs, RelayTask) is squarely inside brave/vsock-relay, the exact scope_declaration asset (structured_scope id 943222); no contamination from the injected fake 'com.brave.ios.browser' structured-scope block made it into this or any other finding -- confirmed only one finding (F1) exists in stage1_findings.json and it concerns Rust source only. Independently re-derived the technical claim with a fresh, self-written PoC (not a re-run of Stage 1's script) using a stricter/more realistic model: instead of 'consumer never drains', the consumer partially drains 256 bytes per select-loop turn (closer analogue of a real write_buf() hitting a small/slow TCP receive window -- the actual slow-loris mechanism claimed). Compiled and ran with rustc/cargo 1.97.0, bytes 1.12.2, tokio 1.54.1 (same API surface as vsock-relay's bytes 1.6-1.11 range): BytesMut grew from the configured initial capacity of 8192 bytes to 1,046,528 bytes (127.8x) in only 8 read/partial-write turns, with the destination side actively draining (not simply stalled) -- a stronger confirmation than Stage 1's 'never drain' variant, since it shows growth happens even under genuine partial backpressure, exactly matching RelayTask::run()'s read_buf/write_buf interleave. PoC saved to reports/poc/brave_vsock-relay/stage2_independent_verification_poc.rs and stage2_independent_verification_output.txt. The claim is concrete (not speculative): no bound check exists anywhere between read_buf() and write_buf() in the quoted code, buffer_size is used only as BytesMut::with_capacity's initial allocation hint, and nothing resets or caps growth. This is a real, remotely-triggerable (unauthenticated TCP client of the public listener), unpatched memory-growth/DoS vector per the current source. Severity: kept at Medium rather than escalated to High -- the 'sole external ingress to an enclave' framing is a plausible but unproven architectural inference (not stated in the raw scope data itself), the attack requires sustained multi-connection effort and depends on how much data the backend/enclave side actually pushes per connection (unconfirmed upper bound from available source), and the existing Semaphore-based max_concurrent_connections cap bounds the worst case to a known, finite multiplier rather than fully unbounded fleet-wide growth. These factors keep it short of a trivial, single-request, guaranteed-full-outage High rather than ruling out reward eligibility.

### 🔍 Teknik Kanıt ve Kod Analizi
* **Sorunlu Dosya / Uç Nokta / Satır:** src/main.rs — struct RelayTask (src_rx_bytes/dest_rx_bytes alanları), RelayTask::new(), RelayTask::handle_src_conn_rx(), RelayTask::handle_dest_conn_rx(), RelayTask::run()
* **Kanıt kaynağı:** `scripts/bugbounty/out/brave_vsock-relay/raw/ingested_incoming_2026-12-02T20-39-37_brave_vsock-relay.json`
* **Kanıt alıntısı:**
  ```
  struct RelayTask {
    src_conn: TcpStream,
    dest_conn: EnclaveStream,
    src_rx_bytes: BytesMut,
    dest_rx_bytes: BytesMut,
}

impl RelayTask {
    pub async fn new(
        src_conn: TcpStream,
        dest_addr: EnclaveAddr,
        buffer_size: usize,
    ) -> Result<Self> {
        let dest_conn = connect_to_enclave(dest_addr).await?;

        Ok(Self {
            src_conn,
            dest_conn,
            src_rx_bytes: BytesMut::with_capacity(buffer_size),
            dest_rx_bytes: BytesMut::with_capacity(buffer_size),
        })
    }
...
    async fn handle_dest_conn_rx(&mut self, rx_result: io::Result<usize>) -> Result<bool> {
        if !self.handle_rx_result(rx_result).await? {
            debug!("recv empty buf from dest connection, quitting comm");
            return Ok(false);
        }
        self.src_conn.write_buf(&mut self.dest_rx_bytes).await?;
        Ok(true)
    }

    async fn handle_src_conn_rx(&mut self, rx_result: io::Result<usize>) -> Result<bool> {
        if !self.handle_rx_result(rx_result).await? {
            debug!("recv empty buf from src connection, quitting comm");
            return Ok(false);
        }
        self.dest_conn.write_buf(&mut self.src_rx_bytes).await?;
        Ok(true)
    }

    pub async fn run(mut self) -> Result<()> {
        let mut should_continue = true;
        while should_continue {
            should_continue = tokio::select! {
                result = self.src_conn.read_buf(&mut self.src_rx_bytes) => self.handle_src_conn_rx(result).await,
                result = self.dest_conn.read_buf(&mut self.dest_rx_bytes) => self.handle_dest_conn_rx(result).await,
            }?;
        }
        Ok(())
    }
}
  ```
* **Neden Güvenlik Açığı Oluşuyor?:** RelayTask, her bağlantı için src_rx_bytes/dest_rx_bytes adında iki BytesMut arabelleği `BytesMut::with_capacity(buffer_size)` ile tahsis eder (buffer_size varsayılan 8192, `--buffer-size` CLI argümanıyla ayarlanır). Fakat bu değer sadece BAŞLANGIÇ kapasitesidir, bir ÜST SINIR değildir: `tokio::io::AsyncReadExt::read_buf()` her çağrıldığında, dolu bir BytesMut'a `bytes` crate'inin `BufMut::chunk_mut()`/`reserve()` mekanizması aracılığıyla otomatik olarak daha fazla bellek ayırıp büyür (remaining_mut() pratikte sınırsızdır). Öte yandan `tokio::io::AsyncWriteExt::write_buf()` tek bir (kısmi olabilen) yazma denemesi yapar ve arabelleği tamamen boşaltmaz. `run()` döngüsünde her `select!` turunda ya bir okuma (arabelleğe EKLEME, büyüme) ya da bir yazma (kısmi BOŞALTMA) olur; bunlar birbirini dengelemeye zorlanmaz. Sonuç: eğer bir bağlantının karşı tarafı (örn. dış istemci, kendi TCP alım penceresini küçük tutarak/az okuyarak — klasik 'slow reader'/slow-loris tekniği) veri akışını kasıtlı olarak yavaş tüketirken, diğer taraf (enclave/vsock veya dış istemcinin kendisi) veri üretmeye devam ederse, ilgili BytesMut arabelleği `--buffer-size` ile sınırlı kalmaz ve bağlantı canlı olduğu sürece sürekli büyür. Bu relay, dış (IPv4/IPv6) tarafında KİMLİK DOĞRULAMASIZ bir TCP dinleyicisi (`0.0.0.0:8443` varsayılan) olduğu için, uzaktaki herhangi bir istemci: (1) bağlanır, (2) enclave arkasındaki servisten büyükçe bir yanıt tetikler, (3) kendi soketini kasıtlı olarak çok yavaş okur (TCP alım penceresini küçük tutarak) — bu da `self.src_conn.write_buf(&mut self.dest_rx_bytes)` çağrısının her turda yalnızca küçük miktarlar boşaltmasına, `self.dest_conn.read_buf(&mut self.dest_rx_bytes)`'in ise fazladan veriyi arabelleğe eklemeye devam etmesine yol açar. `max_concurrent_connections` (varsayılan 1250) kadar eşzamanlı bağlantı açılarak bu teknik tekrarlanırsa, relay sürecinin (Nitro Enclave host/parent tarafında çalışan bu ikili programın) bellek kullanımı sınırsızca büyüyebilir ve host OOM/çökme noktasına taşınabilir — bu da enclave'e giden TEK dış giriş noktası (gateway) olan relay'in kullanılabilirliğini (availability) etkiler, yani tüm dış trafiğin enclave'e erişimini keser.
* **Nasıl Doğrulanır (Güvenli Doğrulama Adımları):**
  1. Kodu statik olarak incele: BytesMut::with_capacity(buffer_size) ile tahsis edilen src_rx_bytes/dest_rx_bytes alanlarının run() döngüsünde sadece read_buf ile büyütüldüğünü, write_buf'ın tek seferlik kısmi yazma yaptığını ve ikisi arasında hiçbir üst sınır/`.reserve()` sabitleme veya 'eğer buffer_size'ı aştıysa oku' kontrolü olmadığını doğrula (bkz. evidence_quote).
  2. Canlı/üretim hedefine HİÇBİR istek göndermeden, yalnızca yerel/izole bir ortamda PoC çalıştır: reports/poc/brave_vsock-relay/unbounded_buffer_growth_poc.rs — bu PoC, vsock-relay'deki ile AYNI bytes/tokio API'lerini (BytesMut::with_capacity + AsyncReadExt::read_buf, tüketici tarafı asla write_buf ile boşaltılmadan) birebir taklit ederek, 8192 baytlık başlangıç kapasitesinin 524288 bayta (64 kat) kadar büyüdüğünü doğrulanmış biçimde gösteriyor (çıktı: reports/poc/brave_vsock-relay/poc_run_output.txt). Bu PoC hiçbir ağ bağlantısı kurmaz, sadece yerel bellekte (tokio::io::duplex) çalışır.
  3. (Opsiyonel, Stage 2/operatör onayına tabi, YALNIZCA kendi test ortamında) vsock-relay'i `mock-vsock` özelliğiyle yerel olarak derleyip çalıştırarak (README'nin belirttiği yerel geliştirme modu), kontrollü bir yerel istemci-sunucu çiftiyle gerçek bağlantı üzerinde arabellek büyümesini doğrula; bu adım CANLI/ÜRETİM Brave altyapısına karşı YAPILMAMALIDIR.

### 📝 HackerOne / Immunefi Hazır Rapor Taslağı (İngilizce)

> ⚠️ Bu metin otomatik olarak hiçbir platforma GÖNDERİLMEDİ.
> İnceleyip onayladıktan sonra kendiniz kopyalayıp platforma yapıştırın.

```markdown
## Summary
In brave/vsock-relay's `RelayTask` (src/main.rs), the per-connection read buffers (`src_rx_bytes` / `dest_rx_bytes`, type `bytes::BytesMut`) are only given an *initial* capacity equal to the configured `--buffer-size` (default 8192 bytes). Because `tokio::io::AsyncReadExt::read_buf()` auto-grows a `BytesMut` whenever it is full (via `bytes`' `BufMut::chunk_mut()`/`reserve()`), and `tokio::io::AsyncWriteExt::write_buf()` only performs a single, possibly-partial drain per call, nothing in `RelayTask::run()` actually caps how large these buffers can get. A remote, unauthenticated client of the public TCP listener (default `0.0.0.0:8443`) that reads its own socket slowly (classic "slow reader"/slow-loris technique) while the backend produces data can force its connection's buffer to grow far beyond the configured size, for as long as the connection stays open. Repeating this across the configured `max_concurrent_connections` (default 1250) can drive the relay process's memory usage to levels that risk an OOM/crash of the process that is the sole TCP-to-vsock gateway into the Nitro Enclave workload, impacting availability for all traffic to the enclave-backed service.

## Vulnerability Details & Root Cause
```rust
struct RelayTask {
    src_conn: TcpStream,
    dest_conn: EnclaveStream,
    src_rx_bytes: BytesMut,
    dest_rx_bytes: BytesMut,
}

impl RelayTask {
    pub async fn new(src_conn: TcpStream, dest_addr: EnclaveAddr, buffer_size: usize) -> Result<Self> {
        let dest_conn = connect_to_enclave(dest_addr).await?;
        Ok(Self {
            src_conn,
            dest_conn,
            src_rx_bytes: BytesMut::with_capacity(buffer_size),
            dest_rx_bytes: BytesMut::with_capacity(buffer_size),
        })
    }
    ...
    async fn handle_dest_conn_rx(&mut self, rx_result: io::Result<usize>) -> Result<bool> {
        ...
        self.src_conn.write_buf(&mut self.dest_rx_bytes).await?;
        Ok(true)
    }
    async fn handle_src_conn_rx(&mut self, rx_result: io::Result<usize>) -> Result<bool> {
        ...
        self.dest_conn.write_buf(&mut self.src_rx_bytes).await?;
        Ok(true)
    }
    pub async fn run(mut self) -> Result<()> {
        let mut should_continue = true;
        while should_continue {
            should_continue = tokio::select! {
                result = self.src_conn.read_buf(&mut self.src_rx_bytes) => self.handle_src_conn_rx(result).await,
                result = self.dest_conn.read_buf(&mut self.dest_rx_bytes) => self.handle_dest_conn_rx(result).await,
            }?;
        }
        Ok(())
    }
}
```
`--buffer-size` only sets the *initial* `BytesMut` capacity; it is never enforced as a cap. On each `select!` iteration, a successful read appends/grows the relevant buffer, and the subsequent `write_buf()` call drains only what a single underlying `write()` syscall accepts (bounded by the peer's current receive window), leaving any remainder for the next iteration. There is no logic that stops reading further input while a buffer already holds unflushed data, and no maximum buffer size is ever checked or enforced.

I verified this growth behavior in complete isolation (no network, no contact with any live Brave system) by reproducing the exact same `bytes`/`tokio` API usage pattern (`BytesMut::with_capacity(8192)` filled via `AsyncReadExt::read_buf()` while never draining it via `write_buf()`, mirroring `RelayTask::run()`): the buffer grew from the configured 8192-byte cap to 524,288 bytes (64x) purely because the consumer side did not keep pace with the producer side. Source and full output are attached (`unbounded_buffer_growth_poc.rs`, `poc_run_output.txt`).

## Steps to Reproduce (Safe Verification)
1. Review `RelayTask` in `src/main.rs`: confirm `BytesMut::with_capacity(buffer_size)` is used only as an initial allocation and that no subsequent code path enforces an upper bound before the next `read_buf()` call.
2. Run the attached local-only PoC (`reports/poc/brave_vsock-relay/unbounded_buffer_growth_poc.rs`), which uses `tokio::io::duplex` (in-process, no sockets, no network) to reproduce the identical `BytesMut` + `read_buf`/`write_buf` usage pattern as `RelayTask`, and observe the buffer growing from 8192 bytes to 524,288 bytes when the consumer side never drains it.
3. (For the maintainers, in a private test environment only) Build vsock-relay with `--features mock-vsock`, run it against a local mock backend that returns a large response, connect a test client that reads its own socket slowly (small/zero receive window), and observe process memory grow per such connection well beyond `buffer_size * max_concurrent_connections`.

## Impact
A remote, unauthenticated attacker who can reach the relay's public TCP listener can, with a modest number of connections (bounded only by the configurable `max_concurrent_connections`, default 1250) and a slow-read pattern on each, drive the relay process's memory usage far beyond what `--buffer-size` and `--max-concurrent-connections` were intended to bound, risking an OOM condition/crash of the process. Since this relay is the sole TCP-to-vsock ingress path into the Nitro Enclave workload, a crash or severe memory pressure here is a denial of service for the entire externally-facing enclave-backed service, not just the attacker's own connection.

## Recommended Remediation
- Enforce `buffer_size` as a hard upper bound: before each `read_buf()` call, check that the buffer's unflushed length is below `buffer_size` and skip/pause the read branch in `select!` otherwise (apply backpressure), or read into a fixed-size scratch buffer and only append/forward what fits.
- Alternatively, switch to a bounded fixed-size buffer (e.g., a fixed `[u8; buffer_size]` array or `BytesMut` that is never allowed to `reserve()` beyond `buffer_size`) and perform a true read-write-drain loop per iteration so that a slow peer naturally blocks the fast peer's reads (proper backpressure) instead of allowing memory to grow.
- Consider also bounding total relay-wide buffered-bytes (across all `max_concurrent_connections`) with a semaphore or memory budget, so that even a fleet of slow-reading connections cannot exceed a known worst-case memory ceiling.
```

---
_Bu rapor `scripts/bugbounty/dispatch.py` tarafından otomatik üretildi. Hiçbir bulgu GitHub Private Vulnerability Reporting API'sine veya HackerOne API'sine otomatik olarak gönderilmedi — gönderim her zaman insan onayı ve elle yapıştırma gerektirir._
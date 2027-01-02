// Independent re-derivation (Stage 2 triager), not copied from Stage 1's PoC.
// Mirrors brave/vsock-relay's exact buffer lifecycle:
//  - BytesMut::with_capacity(buffer_size)   [RelayTask::new]
//  - loop { read_buf(&mut buf) ; <maybe> write_buf(&mut buf) }  [RelayTask::run]
// Here the "write_buf" side is modeled as a slow consumer that only partially
// drains the buffer each turn (like a real write() syscall bounded by a small
// TCP receive window), instead of never draining at all, to be a closer
// analogue of the slow-loris scenario described in the finding.
use bytes::{Buf, BytesMut};
use tokio::io::{duplex, AsyncReadExt, AsyncWriteExt};

const BUFFER_SIZE: usize = 8192; // matches vsock-relay --buffer-size default

#[tokio::main]
async fn main() {
    let (mut writer, mut reader) = duplex(64 * 1024 * 1024);

    // Fast producer: continuously sends data, far exceeding BUFFER_SIZE total.
    let total_to_send = BUFFER_SIZE * 100;
    let producer = tokio::spawn(async move {
        let chunk = vec![0x42u8; 16 * 1024];
        let mut sent = 0usize;
        while sent < total_to_send {
            writer.write_all(&chunk).await.unwrap();
            sent += chunk.len();
        }
        drop(writer);
    });

    let mut buf = BytesMut::with_capacity(BUFFER_SIZE);
    assert_eq!(buf.capacity(), BUFFER_SIZE);

    let mut max_len_seen = 0usize;
    let mut max_cap_seen = 0usize;
    let mut turns = 0usize;

    loop {
        // read side: same call as RelayTask::run()'s read_buf arm
        let n = match reader.read_buf(&mut buf).await {
            Ok(0) => break,
            Ok(n) => n,
            Err(e) => panic!("read error: {e}"),
        };
        let _ = n;

        // write side: a *partial*, slow drain -- only consume a small slice
        // per turn (like write_buf() hitting a small receive window), not
        // the whole buffer. This is the key mechanic from RelayTask: write_buf
        // does a single syscall-bounded write, not a full flush.
        if buf.len() > 256 {
            buf.advance(256); // drain only 256 bytes this turn, like a slow peer
        }

        max_len_seen = max_len_seen.max(buf.len());
        max_cap_seen = max_cap_seen.max(buf.capacity());
        turns += 1;
        if turns > 2_000_000 {
            break; // safety valve
        }
        if max_cap_seen > BUFFER_SIZE * 1000 {
            break; // we've proven unbounded growth well beyond initial cap
        }
    }

    producer.await.unwrap();

    println!("turns = {turns}");
    println!("configured buffer_size = {BUFFER_SIZE}");
    println!("max buffered length seen = {max_len_seen}");
    println!("max capacity seen = {max_cap_seen}");
    println!("growth factor = {:.1}x", max_cap_seen as f64 / BUFFER_SIZE as f64);

    assert!(
        max_cap_seen > BUFFER_SIZE,
        "expected capacity to exceed the configured initial buffer_size"
    );
}

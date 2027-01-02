// Local, isolated PoC (no network, no target contact).
// Demonstrates that vsock-relay's RelayTask buffers (bytes::BytesMut,
// filled via tokio::io::AsyncReadExt::read_buf, as in brave/vsock-relay
// src/main.rs RelayTask::handle_src_conn_rx / handle_dest_conn_rx) are
// NOT capped at the configured `--buffer-size` (default 8192). The
// value only sets the *initial* capacity; BytesMut auto-grows via
// BufMut::chunk_mut()/reserve() on every read_buf() call if the
// buffer is full, exactly as it would in RelayTask::run() while the
// peer side (write_buf) is not draining it as fast as data arrives.
use bytes::BytesMut;
use tokio::io::{AsyncReadExt, duplex};

const CONFIGURED_BUFFER_SIZE: usize = 8192; // matches --buffer-size default in vsock-relay

#[tokio::main]
async fn main() {
    // Simulate a fast "source" peer sending far more data than the
    // configured buffer size, while we never call write_buf() to drain
    // it (modeling a slow/backpressured destination peer, e.g. vsock
    // side under load) -- exactly the same BytesMut + read_buf pattern
    // used in RelayTask.
    let (mut writer, mut reader) = duplex(1024 * 1024 * 64);

    let total_to_send = CONFIGURED_BUFFER_SIZE * 50; // 50x the configured cap
    let feeder = tokio::spawn(async move {
        let chunk = vec![0x41u8; 64 * 1024];
        let mut sent = 0usize;
        while sent < total_to_send {
            use tokio::io::AsyncWriteExt;
            writer.write_all(&chunk).await.unwrap();
            sent += chunk.len();
        }
    });

    // This mirrors: BytesMut::with_capacity(buffer_size) in RelayTask::new
    let mut src_rx_bytes = BytesMut::with_capacity(CONFIGURED_BUFFER_SIZE);

    println!("initial capacity = {}", src_rx_bytes.capacity());
    assert_eq!(src_rx_bytes.capacity(), CONFIGURED_BUFFER_SIZE);

    // Mirror RelayTask::run()'s inner read loop WITHOUT ever draining
    // via write_buf (i.e., destination side never consumes), to show
    // the buffer is not bounded by the configured buffer_size.
    loop {
        let n = reader.read_buf(&mut src_rx_bytes).await.unwrap();
        if n == 0 {
            break;
        }
        if src_rx_bytes.len() >= total_to_send {
            break;
        }
    }

    feeder.await.unwrap();

    println!("bytes buffered = {}", src_rx_bytes.len());
    println!("final capacity = {}", src_rx_bytes.capacity());

    assert!(
        src_rx_bytes.capacity() > CONFIGURED_BUFFER_SIZE,
        "expected BytesMut to grow beyond the configured --buffer-size cap"
    );
    println!(
        "CONFIRMED: buffer grew from configured cap {} to {} bytes ({}x) \
         with destination side never draining it -- buffer_size is only an \
         initial allocation hint, not an upper bound.",
        CONFIGURED_BUFFER_SIZE,
        src_rx_bytes.capacity(),
        src_rx_bytes.capacity() / CONFIGURED_BUFFER_SIZE
    );
}

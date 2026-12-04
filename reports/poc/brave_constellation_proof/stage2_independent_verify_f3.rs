// Independent Stage-2 verification PoC (written from scratch, not copied
// from Stage 1's PoC files) for F3: attacker-controlled encrypted_layers[0]
// causes recover_partial_measurements -> decrypt_next_layer(..).unwrap()
// to panic inside the fully public api::server::aggregate() entry point.
use star_constellation::api::{client, server};

#[test]
fn independent_f3_check_single_attacker_two_layer_message() {
    let epoch = 7u8;
    let threshold = 1u32;
    // 2-layer nested measurement -> exactly one encrypted_layers entry.
    let measurement = vec![vec![9u8, 9, 9, 9, 9], vec![1u8, 2, 3]];

    let mut serialized = client::construct_message_with_local_sampling(
        &measurement,
        epoch,
        threshold,
        &[],
    )
    .expect("client message construction should succeed");

    let len = serialized.len();
    // Independent corruption strategy from Stage 1's PoC: zero out the
    // last 30% of the buffer (encrypted_layers[0] bytes are the tail of
    // the postcard-serialized SerializableNestedMessage since it is the
    // last field), rather than XOR-flipping a middle window.
    let start = len * 70 / 100;
    for b in serialized[start..].iter_mut() {
        *b = 0u8;
    }

    let snms_serialized = vec![serialized];

    let result = std::panic::catch_unwind(|| {
        server::aggregate(&snms_serialized, threshold, epoch, 2)
    });

    match result {
        Ok(agg_res) => {
            panic!(
                "EXPECTED a panic (DoS) but aggregate() returned normally: serde_errors={} recovery_errors={} outputs={}",
                agg_res.num_serde_errors(),
                agg_res.num_recovery_errors(),
                agg_res.outputs().len()
            );
        }
        Err(e) => {
            let msg = if let Some(s) = e.downcast_ref::<String>() {
                s.clone()
            } else if let Some(s) = e.downcast_ref::<&str>() {
                s.to_string()
            } else {
                "<non-string panic payload>".to_string()
            };
            eprintln!("INDEPENDENT VERIFICATION: aggregate() panicked as predicted: {}", msg);
            assert!(
                msg.contains("Result::unwrap()") && msg.contains("Err"),
                "panic message did not match expected unwrap-on-Err pattern: {}",
                msg
            );
        }
    }
}

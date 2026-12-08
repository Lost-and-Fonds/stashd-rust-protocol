use serde_json::Value;
use stashd_protocol::broadcast_world::{broadcast_host, broadcast_plugin};
use stashd_protocol::collection_export_world::collection_export_plugin;
use stashd_protocol::enrichment_world::enrichment_plugin;
use stashd_protocol::input_world::{input_host::*, input_plugin::AcquireReply, io_host};
use stashd_protocol::rpc::{self, Call, DecimalI64, DecimalU64, FiniteF64, Outcome, WireValue};

const ACQUISITION: &str = include_str!("vectors/input-acquisition-vectors.json");
const RPC: &str = include_str!("vectors/rpc-v1-vectors.json");

fn assert_vector<T: WireValue>(value: &Value) -> T {
    let typed = rpc::decode::<T>(value.to_string().as_bytes()).unwrap();
    let encoded: Value = serde_json::from_slice(&rpc::encode(&typed).unwrap()).unwrap();
    assert_eq!(&encoded, value);
    typed
}

#[test]
fn ratified_update_requests_and_replies_are_typed() {
    let acquisition: Value = serde_json::from_str(ACQUISITION).unwrap();
    let mut updates = 0;
    for message in acquisition["wire"].as_array().unwrap() {
        match message["method"].as_str().unwrap() {
            "input-host.update-expectations" => {
                let params = assert_vector::<UpdateExpectationsParams>(&message["params"]);
                let reply = assert_vector::<UpdateExpectationsReply>(&message["result"]);
                let Outcome::Ok(position) = reply else {
                    panic!("canonical update must advance the position");
                };
                assert_eq!(position.scope_revision.0, params.update.base_revision.0 + 1);
                updates += 1;
            }
            "input-plugin.acquire" if message["valid"] == false => {
                assert!(
                    rpc::decode::<AcquireReply>(message["result"].to_string().as_bytes()).is_err()
                );
            }
            "input-plugin.acquire" => {
                assert_vector::<AcquireReply>(&message["result"]);
            }
            _ => {}
        }
    }
    assert_eq!(updates, 2);
    assert_eq!(
        UpdateExpectationsParams::METHOD.as_str(),
        "stashd:plugin/input-host.update-expectations"
    );
}

#[test]
fn assert_exact_encoding_from_direct_typed_callers() {
    let change = ExpectationChange::DeclareComponent(ComponentExpectation {
        key: ComponentKey {
            asset_key: "a".into(),
            component_key: "b".into(),
        },
        exact_bytes: None,
    });
    assert_eq!(
        rpc::encode(&change).unwrap(),
        br#"{"tag":"declare-component","value":{"key":{"asset-key":"a","component-key":"b"},"exact-bytes":null}}"#
    );
    let reply: UpdateExpectationsReply = Outcome::Ok(AcquisitionPosition {
        scope_revision: DecimalU64(u64::MAX),
        capture_basis: None,
        continuation: None,
        coverage: Some(ScopeCoverage::Complete),
    });
    assert_eq!(
        rpc::encode(&reply).unwrap(),
        br#"{"ok":{"scope-revision":"18446744073709551615","capture-basis":null,"continuation":null,"coverage":"complete"}}"#
    );
    let reply: UpdateExpectationsReply = Outcome::Error(AcquisitionError::StaleAuthority);
    assert_eq!(
        rpc::encode(&reply).unwrap(),
        br#"{"error":"stale-authority"}"#
    );
}

#[test]
fn rejects_noncanonical_values_and_preserves_opaque_documents() {
    let invalid_changes = [
        r#"{"tag":"declare-component","value":{"key":{"asset-key":"a","component-key":"b"}}}"#,
        r#"{"tag":"declare-component","value":{"key":{"asset-key":"a","component-key":"b"},"exact-bytes":null,"extra":null}}"#,
        r#"{"tag":"declare-component","value":{"key":{"asset-key":"a","component-key":"b"},"exact-bytes":null,"\u0065xact-bytes":"3"}}"#,
        r#"{"tag":"declare-component","value":{"key":{"asset-key":"a","component-key":"b"},"exact-bytes":3}}"#,
        r#"{"tag":"declare-component","value":{"key":{"asset-key":"a","component-key":"b"},"exact-bytes":"03"}}"#,
        r#"{"tag":"declare-component","value":{"key":{"asset-key":"a","component-key":"b"},"exact-bytes":"18446744073709551616"}}"#,
        r#"{"tag":"seal-scope","value":{"tag":"complete","value":null}}"#,
        r#"{"tag":"seal-scope","value":{"tag":"indeterminate","value":["missing",[]]}}"#,
        r#"{"tag":"seal-scope","value":"interrupted"}"#,
        r#"{"tag":"seal-scope","value":"complete","extra":null}"#,
        r#"{"tag":"seal-scope","value":{"tag":"indeterminate","value":{"message":"\ud800","evidence":[]}}}"#,
        r#"{"tag":"seal-scope","value":"complete"}null"#,
    ];
    for wire in invalid_changes {
        assert!(
            rpc::decode::<ExpectationChange>(wire.as_bytes()).is_err(),
            "{wire}"
        );
    }

    let json = r#" { "number": 1e9999, "repeat": 1, "repeat": 2 } "#;
    let metadata = io_host::PluginMetadata {
        schema: "test".into(),
        json: json.into(),
    };
    let encoded = rpc::encode(&metadata).unwrap();
    let decoded = rpc::decode::<io_host::PluginMetadata>(&encoded).unwrap();
    assert_eq!(decoded.json, json);

    let canonical = br#"{"tag":"seal-scope","value":{"tag":"indeterminate","value":{"message":"missing","evidence":[]}}}"#;
    let decoded = rpc::decode::<ExpectationChange>(canonical).unwrap();
    assert_eq!(rpc::encode(&decoded).unwrap(), canonical);
}

#[test]
fn rpc_vectors_check_duplicates_handles_and_other_world_shapes() {
    let rpc: Value = serde_json::from_str(RPC).unwrap();
    for frame in rpc["raw-duplicate-member-frames"].as_array().unwrap() {
        let bytes = frame["raw-frame"].as_str().unwrap().as_bytes();
        let error = stashd_protocol::rpc::validate_json(bytes).unwrap_err();
        assert!(
            error.to_string().contains("duplicate JSON member"),
            "{frame}: {error}"
        );
    }
    let mut typed = 0;
    for vector in rpc["vectors"].as_array().unwrap() {
        match vector["name"].as_str().unwrap() {
            "owned-byte-stream-handle" => {
                assert_vector::<io_host::ByteStream>(&vector["value"]);
            }
            "broadcast-publish-collection-resource" => {
                assert_vector::<broadcast_plugin::PublishParams>(&vector["params"]);
            }
            "broadcast-publication-report-files" => {
                assert_vector::<broadcast_host::PublicationReporterReportFilesParams>(
                    &vector["params"],
                );
            }
            "staged-writer-finish-canonical-descriptor" => {
                assert_vector::<io_host::StagedWriterFinishReply>(&vector["response-result"]);
            }
            "enrichment-capabilities-local-discovery" => {
                assert_vector::<enrichment_plugin::CapabilitiesParams>(&vector["params"]);
                assert_vector::<enrichment_plugin::CapabilitiesReply>(&vector["response-result"]);
            }
            "host-synthesized-collection-limit" => {
                assert_vector::<collection_export_plugin::ExportCollectionReply>(
                    &vector["lifecycle-response"]["result"],
                );
            }
            _ => continue,
        }
        typed += 1;
    }
    assert_eq!(typed, 6);
    assert!(
        rpc::decode::<io_host::ByteStream>(
            br#"{"$resource":{"type":"stashd:plugin/io-host.staged-writer","id":"x"}}"#
        )
        .is_err()
    );
    assert!(rpc::decode::<collection_export_plugin::ExportCollectionParams>(b"{}").is_err());
}

#[test]
fn frame_count_and_integer_lexemes_are_checked() {
    for invalid in ["1.0", "1e0", "256", "-1", "\"1\""] {
        assert!(rpc::decode::<u8>(invalid.as_bytes()).is_err(), "{invalid}");
    }
    for invalid in ["\"+1\"", "\"01\"", "\"-0\"", "\"1e0\"", "1"] {
        assert!(
            rpc::decode::<DecimalU64>(invalid.as_bytes()).is_err(),
            "{invalid}"
        );
        assert!(
            rpc::decode::<DecimalI64>(invalid.as_bytes()).is_err(),
            "{invalid}"
        );
    }
    assert!(rpc::decode::<FiniteF64>(b"1e9999").is_err());
    assert!(rpc::decode::<FiniteF64>(br#""0.1""#).is_err());
    assert_eq!(
        rpc::decode::<FiniteF64>(b"1.0000000000000002")
            .unwrap()
            .get()
            .to_bits(),
        1.0_f64.to_bits() + 1
    );
    assert!(rpc::validate_json(br#"[1e9999,{"$serde_json::private::Number":"literal"}]"#).is_ok());
    assert!(rpc::validate_json(br#"{"a":0,"\u0061":1}"#).is_err());
    let message = br#"{"protocol":1,"kind":"response","id":"1","invocation":"test","result":null}"#;
    let encoded = rpc::encode_frame(message, message.len().try_into().unwrap()).unwrap();
    let (header, payload) = encoded.split_at(4);
    assert_eq!(
        rpc::frame_length(header.try_into().unwrap(), 4096).unwrap(),
        payload.len()
    );
    assert!(rpc::frame_length(header.try_into().unwrap(), 1).is_err());
    assert!(rpc::frame_length([0; 4], 4096).is_err());
    let rpc::Frame::Response { result, .. } = rpc::decode_frame(payload).unwrap() else {
        panic!("response expected");
    };
    assert_eq!(result.as_bytes(), b"null");
    result.decode::<()>().unwrap();
    let malformed =
        br#"{"protocol":1.0,"kind":"response","id":"1","invocation":"test","result":null}"#;
    assert!(rpc::decode_frame(malformed).is_err());
}

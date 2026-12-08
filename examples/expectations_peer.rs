//! Minimal guest for the independent update-expectations wire test.
use std::{
    error::Error,
    io::{self, Read, Write},
};

use serde_json::{Value, json};
use stashd_protocol::input_world::{input_host::*, input_plugin::*};
use stashd_protocol::rpc::{self, Call, DecimalU64, Frame, Outcome};

const MAX: u32 = 4096;

fn read(input: &mut impl Read) -> Result<Vec<u8>, Box<dyn Error>> {
    let mut header = [0; 4];
    input.read_exact(&mut header)?;
    let mut payload = vec![0; rpc::frame_length(header, MAX)?];
    input.read_exact(&mut payload)?;
    Ok(payload)
}

fn send(output: &mut impl Write, message: Value) -> Result<(), Box<dyn Error>> {
    output.write_all(&rpc::encode_frame(&serde_json::to_vec(&message)?, MAX)?)?;
    output.flush()?;
    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut input = io::stdin().lock();
    let mut output = io::stdout().lock();
    send(
        &mut output,
        json!({"protocol":1,"id":"hello","kind":"request","method":"hello",
               "params":{"min":1,"max":1,"max-frame-bytes":MAX}}),
    )?;
    let hello = read(&mut input)?;
    rpc::validate_json(&hello)?;
    let hello: Value = serde_json::from_slice(&hello)?;
    assert_eq!(
        hello,
        json!({"protocol":1,"id":"hello","kind":"response",
               "result":{"protocol":1,"min":1,"max":1,"max-frame-bytes":MAX}})
    );

    let request = read(&mut input)?;
    let Frame::Request {
        id,
        invocation,
        method,
        params,
    } = rpc::decode_frame(&request)?
    else {
        return Err("expected an Acquire request".into());
    };
    assert_eq!(method, AcquireParams::METHOD.as_str());
    let acquire: AcquireParams = params.decode()?;
    assert_eq!(acquire.request.position.scope_revision, DecimalU64(1));

    let updates = [
        (
            ContinuationUpdate::Keep,
            vec![ExpectationChange::DeclareComponent(ComponentExpectation {
                key: ComponentKey {
                    asset_key: "book".into(),
                    component_key: "page-1".into(),
                },
                exact_bytes: Some(DecimalU64(3)),
            })],
        ),
        (
            ContinuationUpdate::Clear,
            vec![
                ExpectationChange::ReviseSize(AssetExpectation {
                    asset_key: "book".into(),
                    size: ExpectedSize::Exact(DecimalU64(3)),
                }),
                ExpectationChange::SealAsset(AssetCoverage {
                    asset_key: "book".into(),
                    coverage: ScopeCoverage::Complete,
                }),
                ExpectationChange::SealScope(ScopeCoverage::Complete),
            ],
        ),
    ];
    let mut position = acquire.request.position;
    for (index, (continuation, changes)) in updates.into_iter().enumerate() {
        let callback_id = format!("guest-{index}");
        let params = UpdateExpectationsParams {
            update: ExpectationUpdate {
                base_revision: position.scope_revision,
                capture_basis: None,
                changes,
                continuation,
            },
        };
        send(
            &mut output,
            json!({"protocol":1,"id":callback_id,"kind":"request","invocation":invocation,
                   "method":UpdateExpectationsParams::METHOD.as_str(),"params":params}),
        )?;
        let response = read(&mut input)?;
        let Frame::Response {
            id: response_id,
            invocation: response_invocation,
            result,
        } = rpc::decode_frame(&response)?
        else {
            return Err("expected an update-expectations reply".into());
        };
        assert_eq!(response_id, callback_id);
        assert_eq!(response_invocation, invocation);
        let Outcome::Ok(next) = result.decode::<UpdateExpectationsReply>()? else {
            return Err("expected an accepted update".into());
        };
        assert_eq!(next.scope_revision.0, position.scope_revision.0 + 1);
        assert_eq!(next.capture_basis.as_deref(), Some("edition-2"));
        position = next;
    }
    let reply: AcquireReply = Outcome::Ok(AcquisitionResult {
        scope_revision: position.scope_revision,
        outcome: position.coverage.ok_or("expected settled coverage")?,
    });
    send(
        &mut output,
        json!({"protocol":1,"id":id,"kind":"response","invocation":invocation,"result":reply}),
    )
}

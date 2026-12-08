# Stashd Rust Protocol

`stashd-protocol` provides Rust types for the Stashd Plugin API Input,
Broadcast, Enrichment, and Collection Export worlds. It has no runtime or
Core dependency.

The generated declarations implement
[`stashd:plugin@0.20.0`](https://github.com/Lost-and-Fonds/plugin-api/tree/b33c7d9cc9ec0c7cd609aff2900c3652f379d323).
The [RPC v1 specification](https://github.com/Lost-and-Fonds/plugin-api/blob/b33c7d9cc9ec0c7cd609aff2900c3652f379d323/protocol/rpc-v1.md)
defines how the types are transported. Decode untrusted bytes with
`rpc::decode` or `rpc::decode_frame`. These check for repeated JSON members
before interpreting WIT values. WIT strings carrying plugin-owned metadata,
continuations, or evidence retain their exact decoded string contents.
Lifecycle envelopes retain raw payload slices so peers can choose the
type for the method and contract identity before decoding the payload.

The codec handles wire shape. Callers enforce package/version selection,
hello negotiation, invocation correlation, resource ownership, grants and
operation semantics. A typed handle only represents a resource descriptor.

## Verification

`cargo test --locked` builds and tests the library from an independent
checkout or unpacked crate. Consumers compile the checked-in declarations.

To verify or regenerate those declarations, use the public Plugin API
checkout at revision `b33c7d9cc9ec0c7cd609aff2900c3652f379d323` and
`wasm-tools` 1.225.0. Generation runs the release's own WIT normaliser,
checks all its outputs against the release, then renders Rust:

```sh
python3 tools/generate.py --api "$PLUGIN_API" --check
```

Remove `--check` to write the generated Rust and copy the released
conformance vector files.

## Releasing

Require a green `conformance` check on the reviewed revision. Verify licence
and notices and inspect `cargo package --locked --list`. Test the unpacked
crate independently before releasing. The first crates.io publish requires
an API token scoped to `publish-new`; revoke it after bootstrapping. Register
the GitHub Actions `release.yml` workflow and `crates-io` environment in the
crate's Trusted Publishing settings for subsequent publishes.

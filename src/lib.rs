//! Rust representations of the canonical Stashd Plugin API.
//!
//! The world modules expose WIT values and signatures. Native RPC codecs live
//! in [`rpc`]; invocation, resource ownership and policy belong to the caller.

mod generated;
pub mod rpc;

pub use generated::{
    CONTRACT, Method, ResourceKind, World, broadcast_world, collection_export_world,
    enrichment_world, input_world,
};

// Generated from Plugin API b33c7d9cc9ec0c7cd609aff2900c3652f379d323. Do not edit.
// Upstream WIT: Copyright (c) 2026 Hazel Fidecaro (MIT; see LICENSE).
use crate::rpc::{Call, DecodeError};
pub const CONTRACT: &str = "stashd:plugin@0.20.0";
pub mod input_host {
    use super::io_host::CredentialReference;
    use super::io_host::PluginMetadata;
    use super::io_host::StagedArtifact;
    use super::io_host::StagedWriter;
    use crate::rpc::codegen::*;
    #[derive(Debug, PartialEq, serde::Serialize)]
    #[serde(rename_all = "kebab-case")]
    pub struct AcquisitionPage {
        pub position: AcquisitionPosition,
        pub entries: Vec<AcquisitionEntry>,
        pub next: Option<String>,
    }
    impl Decode for AcquisitionPage {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let mut fields = Object::read(raw)?;
            let record = Self {
                position: fields.take("position")?,
                entries: fields.take("entries")?,
                next: fields.take("next")?,
            };
            fields.finish()?;
            Ok(record)
        }
    }
    #[derive(Debug, PartialEq, serde::Serialize)]
    #[serde(rename_all = "kebab-case")]
    pub struct AcquisitionPosition {
        pub scope_revision: DecimalU64,
        pub capture_basis: Option<String>,
        pub continuation: Option<String>,
        pub coverage: Option<ScopeCoverage>,
    }
    impl Decode for AcquisitionPosition {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let mut fields = Object::read(raw)?;
            let record = Self {
                scope_revision: fields.take("scope-revision")?,
                capture_basis: fields.take("capture-basis")?,
                continuation: fields.take("continuation")?,
                coverage: fields.take("coverage")?,
            };
            fields.finish()?;
            Ok(record)
        }
    }
    #[derive(Debug, PartialEq, serde::Serialize)]
    #[serde(rename_all = "kebab-case")]
    pub struct AssetCoverage {
        pub asset_key: String,
        pub coverage: ScopeCoverage,
    }
    impl Decode for AssetCoverage {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let mut fields = Object::read(raw)?;
            let record = Self {
                asset_key: fields.take("asset-key")?,
                coverage: fields.take("coverage")?,
            };
            fields.finish()?;
            Ok(record)
        }
    }
    #[derive(Debug, PartialEq, serde::Serialize)]
    #[serde(rename_all = "kebab-case")]
    pub struct AssetExpectation {
        pub asset_key: String,
        pub size: ExpectedSize,
    }
    impl Decode for AssetExpectation {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let mut fields = Object::read(raw)?;
            let record = Self {
                asset_key: fields.take("asset-key")?,
                size: fields.take("size")?,
            };
            fields.finish()?;
            Ok(record)
        }
    }
    #[derive(Debug, PartialEq, serde::Serialize)]
    #[serde(rename_all = "kebab-case")]
    pub struct AssetState {
        pub expectation: AssetExpectation,
        pub coverage: Option<ScopeCoverage>,
    }
    impl Decode for AssetState {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let mut fields = Object::read(raw)?;
            let record = Self {
                expectation: fields.take("expectation")?,
                coverage: fields.take("coverage")?,
            };
            fields.finish()?;
            Ok(record)
        }
    }
    #[derive(Debug, PartialEq, serde::Serialize)]
    #[serde(rename_all = "kebab-case")]
    pub struct ComponentExpectation {
        pub key: ComponentKey,
        pub exact_bytes: Option<DecimalU64>,
    }
    impl Decode for ComponentExpectation {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let mut fields = Object::read(raw)?;
            let record = Self {
                key: fields.take("key")?,
                exact_bytes: fields.take("exact-bytes")?,
            };
            fields.finish()?;
            Ok(record)
        }
    }
    #[derive(Debug, PartialEq, serde::Serialize)]
    #[serde(rename_all = "kebab-case")]
    pub struct ComponentKey {
        pub asset_key: String,
        pub component_key: String,
    }
    impl Decode for ComponentKey {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let mut fields = Object::read(raw)?;
            let record = Self {
                asset_key: fields.take("asset-key")?,
                component_key: fields.take("component-key")?,
            };
            fields.finish()?;
            Ok(record)
        }
    }
    #[derive(Debug, PartialEq, serde::Serialize)]
    #[serde(rename_all = "kebab-case")]
    pub struct ComponentState {
        pub expectation: ComponentExpectation,
        pub receipt: Option<CustodyReceipt>,
    }
    impl Decode for ComponentState {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let mut fields = Object::read(raw)?;
            let record = Self {
                expectation: fields.take("expectation")?,
                receipt: fields.take("receipt")?,
            };
            fields.finish()?;
            Ok(record)
        }
    }
    #[derive(Debug, PartialEq, serde::Serialize)]
    #[serde(rename_all = "kebab-case")]
    pub struct CustodyReceipt {
        pub id: String,
        pub asset_id: String,
        pub key: ComponentKey,
        pub size_bytes: DecimalU64,
        pub sha512: String,
    }
    impl Decode for CustodyReceipt {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let mut fields = Object::read(raw)?;
            let record = Self {
                id: fields.take("id")?,
                asset_id: fields.take("asset-id")?,
                key: fields.take("key")?,
                size_bytes: fields.take("size-bytes")?,
                sha512: fields.take("sha512")?,
            };
            fields.finish()?;
            Ok(record)
        }
    }
    #[derive(Debug, PartialEq, serde::Serialize)]
    #[serde(rename_all = "kebab-case")]
    pub struct Deficiency {
        pub disposition: DeficiencyDisposition,
        pub diagnostic: OutcomeDiagnostic,
    }
    impl Decode for Deficiency {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let mut fields = Object::read(raw)?;
            let record = Self {
                disposition: fields.take("disposition")?,
                diagnostic: fields.take("diagnostic")?,
            };
            fields.finish()?;
            Ok(record)
        }
    }
    #[derive(Debug, PartialEq, serde::Serialize)]
    #[serde(rename_all = "kebab-case")]
    pub struct DiscoveredExpectations {
        pub item_id: String,
        pub capture_basis: String,
        pub changes: Vec<ExpectationChange>,
    }
    impl Decode for DiscoveredExpectations {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let mut fields = Object::read(raw)?;
            let record = Self {
                item_id: fields.take("item-id")?,
                capture_basis: fields.take("capture-basis")?,
                changes: fields.take("changes")?,
            };
            fields.finish()?;
            Ok(record)
        }
    }
    #[derive(Debug, PartialEq, serde::Serialize)]
    #[serde(rename_all = "kebab-case")]
    pub struct DiscoveredItem {
        pub id: String,
        pub reference: String,
        pub source: Option<Source>,
        pub size_bytes: Option<DecimalU64>,
        pub size_estimated: bool,
        pub metadata: Vec<PluginMetadata>,
    }
    impl Decode for DiscoveredItem {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let mut fields = Object::read(raw)?;
            let record = Self {
                id: fields.take("id")?,
                reference: fields.take("reference")?,
                source: fields.take("source")?,
                size_bytes: fields.take("size-bytes")?,
                size_estimated: fields.take("size-estimated")?,
                metadata: fields.take("metadata")?,
            };
            fields.finish()?;
            Ok(record)
        }
    }
    #[derive(Debug, PartialEq, serde::Serialize)]
    #[serde(rename_all = "kebab-case")]
    pub struct DiscoveryBatch {
        pub items: Vec<DiscoveredItem>,
        pub expectations: Vec<DiscoveredExpectations>,
        pub progress: DiscoveryProgress,
    }
    impl Decode for DiscoveryBatch {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let mut fields = Object::read(raw)?;
            let record = Self {
                items: fields.take("items")?,
                expectations: fields.take("expectations")?,
                progress: fields.take("progress")?,
            };
            fields.finish()?;
            Ok(record)
        }
    }
    #[derive(Debug, PartialEq, serde::Serialize)]
    #[serde(rename_all = "kebab-case")]
    pub struct DiscoveryContinuation {
        pub value: String,
    }
    impl Decode for DiscoveryContinuation {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let mut fields = Object::read(raw)?;
            let record = Self {
                value: fields.take("value")?,
            };
            fields.finish()?;
            Ok(record)
        }
    }
    #[derive(Debug, PartialEq, serde::Serialize)]
    #[serde(rename_all = "kebab-case")]
    pub struct DiscoveryRefreshState {
        pub value: String,
    }
    impl Decode for DiscoveryRefreshState {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let mut fields = Object::read(raw)?;
            let record = Self {
                value: fields.take("value")?,
            };
            fields.finish()?;
            Ok(record)
        }
    }
    #[derive(Debug, PartialEq, serde::Serialize)]
    #[serde(rename_all = "kebab-case")]
    pub struct ExpectationUpdate {
        pub base_revision: DecimalU64,
        pub capture_basis: Option<String>,
        pub changes: Vec<ExpectationChange>,
        pub continuation: ContinuationUpdate,
    }
    impl Decode for ExpectationUpdate {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let mut fields = Object::read(raw)?;
            let record = Self {
                base_revision: fields.take("base-revision")?,
                capture_basis: fields.take("capture-basis")?,
                changes: fields.take("changes")?,
                continuation: fields.take("continuation")?,
            };
            fields.finish()?;
            Ok(record)
        }
    }
    #[derive(Debug, PartialEq, serde::Serialize)]
    #[serde(rename_all = "kebab-case")]
    pub struct OutcomeDiagnostic {
        pub message: String,
        pub evidence: Vec<PluginMetadata>,
    }
    impl Decode for OutcomeDiagnostic {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let mut fields = Object::read(raw)?;
            let record = Self {
                message: fields.take("message")?,
                evidence: fields.take("evidence")?,
            };
            fields.finish()?;
            Ok(record)
        }
    }
    #[derive(Debug, PartialEq, serde::Serialize)]
    #[serde(rename_all = "kebab-case")]
    pub struct ReservedComponent {
        pub reservation: AcquisitionReservation,
        pub authorised_bytes: DecimalU64,
    }
    impl Decode for ReservedComponent {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let mut fields = Object::read(raw)?;
            let record = Self {
                reservation: fields.take("reservation")?,
                authorised_bytes: fields.take("authorised-bytes")?,
            };
            fields.finish()?;
            Ok(record)
        }
    }
    #[derive(Debug, PartialEq, serde::Serialize)]
    #[serde(rename_all = "kebab-case")]
    pub struct Source {
        pub reference: Option<String>,
        pub values: Vec<SourceValue>,
    }
    impl Decode for Source {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let mut fields = Object::read(raw)?;
            let record = Self {
                reference: fields.take("reference")?,
                values: fields.take("values")?,
            };
            fields.finish()?;
            Ok(record)
        }
    }
    #[derive(Debug, PartialEq, serde::Serialize)]
    #[serde(rename_all = "kebab-case")]
    pub struct SourceValue {
        pub key: String,
        pub value: OptionValue,
    }
    impl Decode for SourceValue {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let mut fields = Object::read(raw)?;
            let record = Self {
                key: fields.take("key")?,
                value: fields.take("value")?,
            };
            fields.finish()?;
            Ok(record)
        }
    }
    #[derive(Debug, PartialEq)]
    pub enum AcquisitionEntry {
        Asset(AssetState),
        Component(ComponentState),
    }
    impl serde::Serialize for AcquisitionEntry {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
            match self {
                Self::Asset(value) => Tagged {
                    tag: "asset",
                    value,
                }
                .serialize(serializer),
                Self::Component(value) => Tagged {
                    tag: "component",
                    value,
                }
                .serialize(serializer),
            }
        }
    }
    impl Decode for AcquisitionEntry {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let case = Case::read(raw)?;
            match (case.tag.as_str(), case.value) {
                ("asset", Some(value)) => Ok(Self::Asset(Decode::read(value)?)),
                ("component", Some(value)) => Ok(Self::Component(Decode::read(value)?)),
                _ => Err(DecodeError::invalid("Invalid AcquisitionEntry case")),
            }
        }
    }
    #[derive(Debug, PartialEq)]
    pub enum AcquisitionError {
        StaleAuthority,
        Cancelled,
        Conflict,
        Closed,
        LimitExceeded,
        Capacity,
        Busy,
        NotDeclared,
        ResumeRequired,
        SourceIncompatible,
        Failed(OutcomeDiagnostic),
    }
    impl serde::Serialize for AcquisitionError {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
            match self {
                Self::StaleAuthority => serializer.serialize_str("stale-authority"),
                Self::Cancelled => serializer.serialize_str("cancelled"),
                Self::Conflict => serializer.serialize_str("conflict"),
                Self::Closed => serializer.serialize_str("closed"),
                Self::LimitExceeded => serializer.serialize_str("limit-exceeded"),
                Self::Capacity => serializer.serialize_str("capacity"),
                Self::Busy => serializer.serialize_str("busy"),
                Self::NotDeclared => serializer.serialize_str("not-declared"),
                Self::ResumeRequired => serializer.serialize_str("resume-required"),
                Self::SourceIncompatible => serializer.serialize_str("source-incompatible"),
                Self::Failed(value) => Tagged {
                    tag: "failed",
                    value,
                }
                .serialize(serializer),
            }
        }
    }
    impl Decode for AcquisitionError {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let case = Case::read(raw)?;
            match (case.tag.as_str(), case.value) {
                ("stale-authority", None) => Ok(Self::StaleAuthority),
                ("cancelled", None) => Ok(Self::Cancelled),
                ("conflict", None) => Ok(Self::Conflict),
                ("closed", None) => Ok(Self::Closed),
                ("limit-exceeded", None) => Ok(Self::LimitExceeded),
                ("capacity", None) => Ok(Self::Capacity),
                ("busy", None) => Ok(Self::Busy),
                ("not-declared", None) => Ok(Self::NotDeclared),
                ("resume-required", None) => Ok(Self::ResumeRequired),
                ("source-incompatible", None) => Ok(Self::SourceIncompatible),
                ("failed", Some(value)) => Ok(Self::Failed(Decode::read(value)?)),
                _ => Err(DecodeError::invalid("Invalid AcquisitionError case")),
            }
        }
    }
    #[derive(Debug, PartialEq)]
    pub enum ContinuationUpdate {
        Keep,
        Set(String),
        Clear,
    }
    impl serde::Serialize for ContinuationUpdate {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
            match self {
                Self::Keep => serializer.serialize_str("keep"),
                Self::Set(value) => Tagged { tag: "set", value }.serialize(serializer),
                Self::Clear => serializer.serialize_str("clear"),
            }
        }
    }
    impl Decode for ContinuationUpdate {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let case = Case::read(raw)?;
            match (case.tag.as_str(), case.value) {
                ("keep", None) => Ok(Self::Keep),
                ("set", Some(value)) => Ok(Self::Set(Decode::read(value)?)),
                ("clear", None) => Ok(Self::Clear),
                _ => Err(DecodeError::invalid("Invalid ContinuationUpdate case")),
            }
        }
    }
    #[derive(Debug, PartialEq)]
    pub enum CredentialError {
        Denied,
        Unavailable,
    }
    impl serde::Serialize for CredentialError {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
            match self {
                Self::Denied => serializer.serialize_str("denied"),
                Self::Unavailable => serializer.serialize_str("unavailable"),
            }
        }
    }
    impl Decode for CredentialError {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let case = Case::read(raw)?;
            match (case.tag.as_str(), case.value) {
                ("denied", None) => Ok(Self::Denied),
                ("unavailable", None) => Ok(Self::Unavailable),
                _ => Err(DecodeError::invalid("Invalid CredentialError case")),
            }
        }
    }
    #[derive(Debug, PartialEq)]
    pub enum DiscoveryCommitError {
        Rejected,
    }
    impl serde::Serialize for DiscoveryCommitError {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
            match self {
                Self::Rejected => serializer.serialize_str("rejected"),
            }
        }
    }
    impl Decode for DiscoveryCommitError {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let case = Case::read(raw)?;
            match (case.tag.as_str(), case.value) {
                ("rejected", None) => Ok(Self::Rejected),
                _ => Err(DecodeError::invalid("Invalid DiscoveryCommitError case")),
            }
        }
    }
    #[derive(Debug, PartialEq)]
    pub enum DiscoveryFinish {
        Exhaustive(Option<DiscoveryRefreshState>),
        Partial(Vec<Deficiency>),
        Indeterminate(OutcomeDiagnostic),
    }
    impl serde::Serialize for DiscoveryFinish {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
            match self {
                Self::Exhaustive(value) => Tagged {
                    tag: "exhaustive",
                    value,
                }
                .serialize(serializer),
                Self::Partial(value) => Tagged {
                    tag: "partial",
                    value,
                }
                .serialize(serializer),
                Self::Indeterminate(value) => Tagged {
                    tag: "indeterminate",
                    value,
                }
                .serialize(serializer),
            }
        }
    }
    impl Decode for DiscoveryFinish {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let case = Case::read(raw)?;
            match (case.tag.as_str(), case.value) {
                ("exhaustive", Some(value)) => Ok(Self::Exhaustive(Decode::read(value)?)),
                ("partial", Some(value)) => Ok(Self::Partial(Decode::read(value)?)),
                ("indeterminate", Some(value)) => Ok(Self::Indeterminate(Decode::read(value)?)),
                _ => Err(DecodeError::invalid("Invalid DiscoveryFinish case")),
            }
        }
    }
    #[derive(Debug, PartialEq)]
    pub enum DiscoveryProgress {
        More(DiscoveryContinuation),
        Finished(DiscoveryFinish),
    }
    impl serde::Serialize for DiscoveryProgress {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
            match self {
                Self::More(value) => Tagged { tag: "more", value }.serialize(serializer),
                Self::Finished(value) => Tagged {
                    tag: "finished",
                    value,
                }
                .serialize(serializer),
            }
        }
    }
    impl Decode for DiscoveryProgress {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let case = Case::read(raw)?;
            match (case.tag.as_str(), case.value) {
                ("more", Some(value)) => Ok(Self::More(Decode::read(value)?)),
                ("finished", Some(value)) => Ok(Self::Finished(Decode::read(value)?)),
                _ => Err(DecodeError::invalid("Invalid DiscoveryProgress case")),
            }
        }
    }
    #[derive(Debug, PartialEq)]
    pub enum ExpectationChange {
        DeclareAsset(AssetExpectation),
        DeclareComponent(ComponentExpectation),
        ReviseSize(AssetExpectation),
        SealAsset(AssetCoverage),
        SealScope(ScopeCoverage),
    }
    impl serde::Serialize for ExpectationChange {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
            match self {
                Self::DeclareAsset(value) => Tagged {
                    tag: "declare-asset",
                    value,
                }
                .serialize(serializer),
                Self::DeclareComponent(value) => Tagged {
                    tag: "declare-component",
                    value,
                }
                .serialize(serializer),
                Self::ReviseSize(value) => Tagged {
                    tag: "revise-size",
                    value,
                }
                .serialize(serializer),
                Self::SealAsset(value) => Tagged {
                    tag: "seal-asset",
                    value,
                }
                .serialize(serializer),
                Self::SealScope(value) => Tagged {
                    tag: "seal-scope",
                    value,
                }
                .serialize(serializer),
            }
        }
    }
    impl Decode for ExpectationChange {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let case = Case::read(raw)?;
            match (case.tag.as_str(), case.value) {
                ("declare-asset", Some(value)) => Ok(Self::DeclareAsset(Decode::read(value)?)),
                ("declare-component", Some(value)) => {
                    Ok(Self::DeclareComponent(Decode::read(value)?))
                }
                ("revise-size", Some(value)) => Ok(Self::ReviseSize(Decode::read(value)?)),
                ("seal-asset", Some(value)) => Ok(Self::SealAsset(Decode::read(value)?)),
                ("seal-scope", Some(value)) => Ok(Self::SealScope(Decode::read(value)?)),
                _ => Err(DecodeError::invalid("Invalid ExpectationChange case")),
            }
        }
    }
    #[derive(Debug, PartialEq)]
    pub enum ExpectedSize {
        Exact(DecimalU64),
        Estimated(DecimalU64),
        Unknown(OutcomeDiagnostic),
    }
    impl serde::Serialize for ExpectedSize {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
            match self {
                Self::Exact(value) => Tagged {
                    tag: "exact",
                    value,
                }
                .serialize(serializer),
                Self::Estimated(value) => Tagged {
                    tag: "estimated",
                    value,
                }
                .serialize(serializer),
                Self::Unknown(value) => Tagged {
                    tag: "unknown",
                    value,
                }
                .serialize(serializer),
            }
        }
    }
    impl Decode for ExpectedSize {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let case = Case::read(raw)?;
            match (case.tag.as_str(), case.value) {
                ("exact", Some(value)) => Ok(Self::Exact(Decode::read(value)?)),
                ("estimated", Some(value)) => Ok(Self::Estimated(Decode::read(value)?)),
                ("unknown", Some(value)) => Ok(Self::Unknown(Decode::read(value)?)),
                _ => Err(DecodeError::invalid("Invalid ExpectedSize case")),
            }
        }
    }
    #[derive(Debug, PartialEq)]
    pub enum OptionValue {
        Boolean(bool),
        Number(DecimalI64),
        Text(String),
    }
    impl serde::Serialize for OptionValue {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
            match self {
                Self::Boolean(value) => Tagged {
                    tag: "boolean",
                    value,
                }
                .serialize(serializer),
                Self::Number(value) => Tagged {
                    tag: "number",
                    value,
                }
                .serialize(serializer),
                Self::Text(value) => Tagged { tag: "text", value }.serialize(serializer),
            }
        }
    }
    impl Decode for OptionValue {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let case = Case::read(raw)?;
            match (case.tag.as_str(), case.value) {
                ("boolean", Some(value)) => Ok(Self::Boolean(Decode::read(value)?)),
                ("number", Some(value)) => Ok(Self::Number(Decode::read(value)?)),
                ("text", Some(value)) => Ok(Self::Text(Decode::read(value)?)),
                _ => Err(DecodeError::invalid("Invalid OptionValue case")),
            }
        }
    }
    #[derive(Debug, PartialEq)]
    pub enum ReservationResult {
        Reserved(ReservedComponent),
        AlreadyAccepted(CustodyReceipt),
    }
    impl serde::Serialize for ReservationResult {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
            match self {
                Self::Reserved(value) => Tagged {
                    tag: "reserved",
                    value,
                }
                .serialize(serializer),
                Self::AlreadyAccepted(value) => Tagged {
                    tag: "already-accepted",
                    value,
                }
                .serialize(serializer),
            }
        }
    }
    impl Decode for ReservationResult {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let case = Case::read(raw)?;
            match (case.tag.as_str(), case.value) {
                ("reserved", Some(value)) => Ok(Self::Reserved(Decode::read(value)?)),
                ("already-accepted", Some(value)) => {
                    Ok(Self::AlreadyAccepted(Decode::read(value)?))
                }
                _ => Err(DecodeError::invalid("Invalid ReservationResult case")),
            }
        }
    }
    #[derive(Debug, PartialEq)]
    pub enum ScopeCoverage {
        Complete,
        Partial(Vec<Deficiency>),
        Indeterminate(OutcomeDiagnostic),
    }
    impl serde::Serialize for ScopeCoverage {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
            match self {
                Self::Complete => serializer.serialize_str("complete"),
                Self::Partial(value) => Tagged {
                    tag: "partial",
                    value,
                }
                .serialize(serializer),
                Self::Indeterminate(value) => Tagged {
                    tag: "indeterminate",
                    value,
                }
                .serialize(serializer),
            }
        }
    }
    impl Decode for ScopeCoverage {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let case = Case::read(raw)?;
            match (case.tag.as_str(), case.value) {
                ("complete", None) => Ok(Self::Complete),
                ("partial", Some(value)) => Ok(Self::Partial(Decode::read(value)?)),
                ("indeterminate", Some(value)) => Ok(Self::Indeterminate(Decode::read(value)?)),
                _ => Err(DecodeError::invalid("Invalid ScopeCoverage case")),
            }
        }
    }
    #[derive(Debug, PartialEq)]
    pub enum SourceCompatibility {
        Compatible(OutcomeDiagnostic),
        Changed(OutcomeDiagnostic),
        Unverifiable(OutcomeDiagnostic),
    }
    impl serde::Serialize for SourceCompatibility {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
            match self {
                Self::Compatible(value) => Tagged {
                    tag: "compatible",
                    value,
                }
                .serialize(serializer),
                Self::Changed(value) => Tagged {
                    tag: "changed",
                    value,
                }
                .serialize(serializer),
                Self::Unverifiable(value) => Tagged {
                    tag: "unverifiable",
                    value,
                }
                .serialize(serializer),
            }
        }
    }
    impl Decode for SourceCompatibility {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let case = Case::read(raw)?;
            match (case.tag.as_str(), case.value) {
                ("compatible", Some(value)) => Ok(Self::Compatible(Decode::read(value)?)),
                ("changed", Some(value)) => Ok(Self::Changed(Decode::read(value)?)),
                ("unverifiable", Some(value)) => Ok(Self::Unverifiable(Decode::read(value)?)),
                _ => Err(DecodeError::invalid("Invalid SourceCompatibility case")),
            }
        }
    }
    #[derive(Debug, PartialEq)]
    pub enum DeficiencyDisposition {
        Retryable,
        Terminal,
        Unknown,
    }
    impl serde::Serialize for DeficiencyDisposition {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
            match self {
                Self::Retryable => serializer.serialize_str("retryable"),
                Self::Terminal => serializer.serialize_str("terminal"),
                Self::Unknown => serializer.serialize_str("unknown"),
            }
        }
    }
    impl Decode for DeficiencyDisposition {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let case = Case::read(raw)?;
            match (case.tag.as_str(), case.value) {
                ("retryable", None) => Ok(Self::Retryable),
                ("terminal", None) => Ok(Self::Terminal),
                ("unknown", None) => Ok(Self::Unknown),
                _ => Err(DecodeError::invalid("Invalid DeficiencyDisposition case")),
            }
        }
    }
    #[derive(Debug, PartialEq)]
    pub enum CredentialAccessResource {}
    impl Resource for CredentialAccessResource {
        const KIND: super::ResourceKind = super::ResourceKind::InputHostCredentialAccess;
    }
    pub type CredentialAccess = Handle<CredentialAccessResource>;
    #[derive(Debug, PartialEq)]
    pub enum AcquisitionReservationResource {}
    impl Resource for AcquisitionReservationResource {
        const KIND: super::ResourceKind = super::ResourceKind::InputHostAcquisitionReservation;
    }
    pub type AcquisitionReservation = Handle<AcquisitionReservationResource>;
    #[derive(Debug, PartialEq, serde::Serialize)]
    #[serde(rename_all = "kebab-case")]
    pub struct OpenCredentialParams {
        pub reference: CredentialReference,
    }
    impl Decode for OpenCredentialParams {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let mut fields = Object::read(raw)?;
            let record = Self {
                reference: fields.take("reference")?,
            };
            fields.finish()?;
            Ok(record)
        }
    }
    pub type OpenCredentialReply = Outcome<CredentialAccess, CredentialError>;
    impl super::Call for OpenCredentialParams {
        const METHOD: super::Method = super::Method::InputHostOpenCredential;
        type Reply = OpenCredentialReply;
    }
    #[derive(Debug, PartialEq, serde::Serialize)]
    #[serde(rename_all = "kebab-case")]
    pub struct CommitDiscoveryBatchParams {
        pub batch: DiscoveryBatch,
    }
    impl Decode for CommitDiscoveryBatchParams {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let mut fields = Object::read(raw)?;
            let record = Self {
                batch: fields.take("batch")?,
            };
            fields.finish()?;
            Ok(record)
        }
    }
    pub type CommitDiscoveryBatchReply = Outcome<(), DiscoveryCommitError>;
    impl super::Call for CommitDiscoveryBatchParams {
        const METHOD: super::Method = super::Method::InputHostCommitDiscoveryBatch;
        type Reply = CommitDiscoveryBatchReply;
    }
    #[derive(Debug, PartialEq, serde::Serialize)]
    #[serde(rename_all = "kebab-case")]
    pub struct AcquisitionStateParams {
        pub cursor: Option<String>,
        pub maximum: u32,
    }
    impl Decode for AcquisitionStateParams {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let mut fields = Object::read(raw)?;
            let record = Self {
                cursor: fields.take("cursor")?,
                maximum: fields.take("maximum")?,
            };
            fields.finish()?;
            Ok(record)
        }
    }
    pub type AcquisitionStateReply = Outcome<AcquisitionPage, AcquisitionError>;
    impl super::Call for AcquisitionStateParams {
        const METHOD: super::Method = super::Method::InputHostAcquisitionState;
        type Reply = AcquisitionStateReply;
    }
    #[derive(Debug, PartialEq, serde::Serialize)]
    #[serde(rename_all = "kebab-case")]
    pub struct ConfirmResumeParams {
        pub capture_basis: String,
        pub compatibility: SourceCompatibility,
    }
    impl Decode for ConfirmResumeParams {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let mut fields = Object::read(raw)?;
            let record = Self {
                capture_basis: fields.take("capture-basis")?,
                compatibility: fields.take("compatibility")?,
            };
            fields.finish()?;
            Ok(record)
        }
    }
    pub type ConfirmResumeReply = Outcome<(), AcquisitionError>;
    impl super::Call for ConfirmResumeParams {
        const METHOD: super::Method = super::Method::InputHostConfirmResume;
        type Reply = ConfirmResumeReply;
    }
    #[derive(Debug, PartialEq, serde::Serialize)]
    #[serde(rename_all = "kebab-case")]
    pub struct UpdateExpectationsParams {
        pub update: ExpectationUpdate,
    }
    impl Decode for UpdateExpectationsParams {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let mut fields = Object::read(raw)?;
            let record = Self {
                update: fields.take("update")?,
            };
            fields.finish()?;
            Ok(record)
        }
    }
    pub type UpdateExpectationsReply = Outcome<AcquisitionPosition, AcquisitionError>;
    impl super::Call for UpdateExpectationsParams {
        const METHOD: super::Method = super::Method::InputHostUpdateExpectations;
        type Reply = UpdateExpectationsReply;
    }
    #[derive(Debug, PartialEq, serde::Serialize)]
    #[serde(rename_all = "kebab-case")]
    pub struct ReserveParams {
        pub key: ComponentKey,
    }
    impl Decode for ReserveParams {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let mut fields = Object::read(raw)?;
            let record = Self {
                key: fields.take("key")?,
            };
            fields.finish()?;
            Ok(record)
        }
    }
    pub type ReserveReply = Outcome<ReservationResult, AcquisitionError>;
    impl super::Call for ReserveParams {
        const METHOD: super::Method = super::Method::InputHostReserve;
        type Reply = ReserveReply;
    }
    #[derive(Debug, PartialEq, serde::Serialize)]
    #[serde(rename_all = "kebab-case")]
    pub struct CredentialAccessReadParams {
        #[serde(rename = "self")]
        pub receiver: Borrowed<CredentialAccess>,
    }
    impl Decode for CredentialAccessReadParams {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let mut fields = Object::read(raw)?;
            let record = Self {
                receiver: fields.take("self")?,
            };
            fields.finish()?;
            Ok(record)
        }
    }
    pub type CredentialAccessReadReply = Outcome<String, CredentialError>;
    impl super::Call for CredentialAccessReadParams {
        const METHOD: super::Method = super::Method::InputHostCredentialAccessRead;
        type Reply = CredentialAccessReadReply;
    }
    #[derive(Debug, PartialEq, serde::Serialize)]
    #[serde(rename_all = "kebab-case")]
    pub struct AcquisitionReservationExtendParams {
        #[serde(rename = "self")]
        pub receiver: Borrowed<AcquisitionReservation>,
        pub additional_bytes: DecimalU64,
    }
    impl Decode for AcquisitionReservationExtendParams {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let mut fields = Object::read(raw)?;
            let record = Self {
                receiver: fields.take("self")?,
                additional_bytes: fields.take("additional-bytes")?,
            };
            fields.finish()?;
            Ok(record)
        }
    }
    pub type AcquisitionReservationExtendReply = Outcome<DecimalU64, AcquisitionError>;
    impl super::Call for AcquisitionReservationExtendParams {
        const METHOD: super::Method = super::Method::InputHostAcquisitionReservationExtend;
        type Reply = AcquisitionReservationExtendReply;
    }
    #[derive(Debug, PartialEq, serde::Serialize)]
    #[serde(rename_all = "kebab-case")]
    pub struct AcquisitionReservationOpenWriterParams {
        #[serde(rename = "self")]
        pub receiver: Borrowed<AcquisitionReservation>,
        pub media_type: Option<String>,
        pub metadata: Vec<PluginMetadata>,
    }
    impl Decode for AcquisitionReservationOpenWriterParams {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let mut fields = Object::read(raw)?;
            let record = Self {
                receiver: fields.take("self")?,
                media_type: fields.take("media-type")?,
                metadata: fields.take("metadata")?,
            };
            fields.finish()?;
            Ok(record)
        }
    }
    pub type AcquisitionReservationOpenWriterReply = Outcome<StagedWriter, AcquisitionError>;
    impl super::Call for AcquisitionReservationOpenWriterParams {
        const METHOD: super::Method = super::Method::InputHostAcquisitionReservationOpenWriter;
        type Reply = AcquisitionReservationOpenWriterReply;
    }
    #[derive(Debug, PartialEq, serde::Serialize)]
    #[serde(rename_all = "kebab-case")]
    pub struct AcquisitionReservationCheckpointParams {
        #[serde(rename = "self")]
        pub receiver: Borrowed<AcquisitionReservation>,
        pub artifact: StagedArtifact,
        pub continuation: ContinuationUpdate,
    }
    impl Decode for AcquisitionReservationCheckpointParams {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let mut fields = Object::read(raw)?;
            let record = Self {
                receiver: fields.take("self")?,
                artifact: fields.take("artifact")?,
                continuation: fields.take("continuation")?,
            };
            fields.finish()?;
            Ok(record)
        }
    }
    pub type AcquisitionReservationCheckpointReply = Outcome<CustodyReceipt, AcquisitionError>;
    impl super::Call for AcquisitionReservationCheckpointParams {
        const METHOD: super::Method = super::Method::InputHostAcquisitionReservationCheckpoint;
        type Reply = AcquisitionReservationCheckpointReply;
    }
}
pub mod input_plugin {
    use super::input_host::AcquisitionPosition;
    use super::input_host::DiscoveredItem;
    use super::input_host::DiscoveryContinuation;
    use super::input_host::DiscoveryRefreshState;
    use super::input_host::OptionValue;
    use super::input_host::ScopeCoverage;
    use super::input_host::Source;
    use super::io_host::CredentialBinding;
    use super::io_host::PluginMetadata;
    use super::plugin_types::PluginErrorDetail;
    use crate::rpc::codegen::*;
    #[derive(Debug, PartialEq, serde::Serialize)]
    #[serde(rename_all = "kebab-case")]
    pub struct AcquisitionOptions {
        pub options: Vec<InputOption>,
        pub credentials: Vec<CredentialBinding>,
    }
    impl Decode for AcquisitionOptions {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let mut fields = Object::read(raw)?;
            let record = Self {
                options: fields.take("options")?,
                credentials: fields.take("credentials")?,
            };
            fields.finish()?;
            Ok(record)
        }
    }
    #[derive(Debug, PartialEq, serde::Serialize)]
    #[serde(rename_all = "kebab-case")]
    pub struct AcquisitionRequest {
        pub intent: AcquisitionIntent,
        pub position: AcquisitionPosition,
        pub maximum_changes_per_update: u32,
        pub maximum_entries_per_page: u32,
    }
    impl Decode for AcquisitionRequest {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let mut fields = Object::read(raw)?;
            let record = Self {
                intent: fields.take("intent")?,
                position: fields.take("position")?,
                maximum_changes_per_update: fields.take("maximum-changes-per-update")?,
                maximum_entries_per_page: fields.take("maximum-entries-per-page")?,
            };
            fields.finish()?;
            Ok(record)
        }
    }
    #[derive(Debug, PartialEq, serde::Serialize)]
    #[serde(rename_all = "kebab-case")]
    pub struct AcquisitionResult {
        pub scope_revision: DecimalU64,
        pub outcome: ScopeCoverage,
    }
    impl Decode for AcquisitionResult {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let mut fields = Object::read(raw)?;
            let record = Self {
                scope_revision: fields.take("scope-revision")?,
                outcome: fields.take("outcome")?,
            };
            fields.finish()?;
            Ok(record)
        }
    }
    #[derive(Debug, PartialEq, serde::Serialize)]
    #[serde(rename_all = "kebab-case")]
    pub struct DiscoveryRequest {
        pub input_id: String,
        pub intent: DiscoveryIntent,
        pub options: Vec<InputOption>,
        pub continuation: Option<DiscoveryContinuation>,
        pub refresh_state: Option<DiscoveryRefreshState>,
        pub maximum_items_per_batch: u32,
        pub maximum_expectation_changes_per_batch: u32,
    }
    impl Decode for DiscoveryRequest {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let mut fields = Object::read(raw)?;
            let record = Self {
                input_id: fields.take("input-id")?,
                intent: fields.take("intent")?,
                options: fields.take("options")?,
                continuation: fields.take("continuation")?,
                refresh_state: fields.take("refresh-state")?,
                maximum_items_per_batch: fields.take("maximum-items-per-batch")?,
                maximum_expectation_changes_per_batch: fields
                    .take("maximum-expectation-changes-per-batch")?,
            };
            fields.finish()?;
            Ok(record)
        }
    }
    #[derive(Debug, PartialEq, serde::Serialize)]
    #[serde(rename_all = "kebab-case")]
    pub struct InputOption {
        pub key: String,
        pub value: OptionValue,
    }
    impl Decode for InputOption {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let mut fields = Object::read(raw)?;
            let record = Self {
                key: fields.take("key")?,
                value: fields.take("value")?,
            };
            fields.finish()?;
            Ok(record)
        }
    }
    #[derive(Debug, PartialEq, serde::Serialize)]
    #[serde(rename_all = "kebab-case")]
    pub struct ResolvedInput {
        pub id: String,
        pub canonical_reference: Option<String>,
        pub estimated_item_count: Option<u32>,
        pub size_bytes: Option<DecimalU64>,
        pub size_estimated: bool,
        pub metadata: Vec<PluginMetadata>,
    }
    impl Decode for ResolvedInput {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let mut fields = Object::read(raw)?;
            let record = Self {
                id: fields.take("id")?,
                canonical_reference: fields.take("canonical-reference")?,
                estimated_item_count: fields.take("estimated-item-count")?,
                size_bytes: fields.take("size-bytes")?,
                size_estimated: fields.take("size-estimated")?,
                metadata: fields.take("metadata")?,
            };
            fields.finish()?;
            Ok(record)
        }
    }
    #[derive(Debug, PartialEq)]
    pub enum PluginError {
        Unsupported(PluginErrorDetail),
        NotFound(PluginErrorDetail),
        CredentialDenied(PluginErrorDetail),
        CredentialUnavailable(PluginErrorDetail),
        Authentication(PluginErrorDetail),
        RateLimited(PluginErrorDetail),
        Unavailable(PluginErrorDetail),
        InvalidData(PluginErrorDetail),
        Failed(PluginErrorDetail),
    }
    impl serde::Serialize for PluginError {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
            match self {
                Self::Unsupported(value) => Tagged {
                    tag: "unsupported",
                    value,
                }
                .serialize(serializer),
                Self::NotFound(value) => Tagged {
                    tag: "not-found",
                    value,
                }
                .serialize(serializer),
                Self::CredentialDenied(value) => Tagged {
                    tag: "credential-denied",
                    value,
                }
                .serialize(serializer),
                Self::CredentialUnavailable(value) => Tagged {
                    tag: "credential-unavailable",
                    value,
                }
                .serialize(serializer),
                Self::Authentication(value) => Tagged {
                    tag: "authentication",
                    value,
                }
                .serialize(serializer),
                Self::RateLimited(value) => Tagged {
                    tag: "rate-limited",
                    value,
                }
                .serialize(serializer),
                Self::Unavailable(value) => Tagged {
                    tag: "unavailable",
                    value,
                }
                .serialize(serializer),
                Self::InvalidData(value) => Tagged {
                    tag: "invalid-data",
                    value,
                }
                .serialize(serializer),
                Self::Failed(value) => Tagged {
                    tag: "failed",
                    value,
                }
                .serialize(serializer),
            }
        }
    }
    impl Decode for PluginError {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let case = Case::read(raw)?;
            match (case.tag.as_str(), case.value) {
                ("unsupported", Some(value)) => Ok(Self::Unsupported(Decode::read(value)?)),
                ("not-found", Some(value)) => Ok(Self::NotFound(Decode::read(value)?)),
                ("credential-denied", Some(value)) => {
                    Ok(Self::CredentialDenied(Decode::read(value)?))
                }
                ("credential-unavailable", Some(value)) => {
                    Ok(Self::CredentialUnavailable(Decode::read(value)?))
                }
                ("authentication", Some(value)) => Ok(Self::Authentication(Decode::read(value)?)),
                ("rate-limited", Some(value)) => Ok(Self::RateLimited(Decode::read(value)?)),
                ("unavailable", Some(value)) => Ok(Self::Unavailable(Decode::read(value)?)),
                ("invalid-data", Some(value)) => Ok(Self::InvalidData(Decode::read(value)?)),
                ("failed", Some(value)) => Ok(Self::Failed(Decode::read(value)?)),
                _ => Err(DecodeError::invalid("Invalid PluginError case")),
            }
        }
    }
    #[derive(Debug, PartialEq)]
    pub enum AcquisitionIntent {
        New,
        Resume,
        RetryMissing,
    }
    impl serde::Serialize for AcquisitionIntent {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
            match self {
                Self::New => serializer.serialize_str("new"),
                Self::Resume => serializer.serialize_str("resume"),
                Self::RetryMissing => serializer.serialize_str("retry-missing"),
            }
        }
    }
    impl Decode for AcquisitionIntent {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let case = Case::read(raw)?;
            match (case.tag.as_str(), case.value) {
                ("new", None) => Ok(Self::New),
                ("resume", None) => Ok(Self::Resume),
                ("retry-missing", None) => Ok(Self::RetryMissing),
                _ => Err(DecodeError::invalid("Invalid AcquisitionIntent case")),
            }
        }
    }
    #[derive(Debug, PartialEq)]
    pub enum DiscoveryIntent {
        Refresh,
        Complete,
    }
    impl serde::Serialize for DiscoveryIntent {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
            match self {
                Self::Refresh => serializer.serialize_str("refresh"),
                Self::Complete => serializer.serialize_str("complete"),
            }
        }
    }
    impl Decode for DiscoveryIntent {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let case = Case::read(raw)?;
            match (case.tag.as_str(), case.value) {
                ("refresh", None) => Ok(Self::Refresh),
                ("complete", None) => Ok(Self::Complete),
                _ => Err(DecodeError::invalid("Invalid DiscoveryIntent case")),
            }
        }
    }
    #[derive(Debug, PartialEq, serde::Serialize)]
    #[serde(rename_all = "kebab-case")]
    pub struct CanResolveParams {
        pub source: Source,
    }
    impl Decode for CanResolveParams {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let mut fields = Object::read(raw)?;
            let record = Self {
                source: fields.take("source")?,
            };
            fields.finish()?;
            Ok(record)
        }
    }
    pub type CanResolveReply = bool;
    impl super::Call for CanResolveParams {
        const METHOD: super::Method = super::Method::InputPluginCanResolve;
        type Reply = CanResolveReply;
    }
    #[derive(Debug, PartialEq, serde::Serialize)]
    #[serde(rename_all = "kebab-case")]
    pub struct ResolveParams {
        pub source: Source,
        pub credentials: Vec<CredentialBinding>,
    }
    impl Decode for ResolveParams {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let mut fields = Object::read(raw)?;
            let record = Self {
                source: fields.take("source")?,
                credentials: fields.take("credentials")?,
            };
            fields.finish()?;
            Ok(record)
        }
    }
    pub type ResolveReply = Outcome<ResolvedInput, PluginError>;
    impl super::Call for ResolveParams {
        const METHOD: super::Method = super::Method::InputPluginResolve;
        type Reply = ResolveReply;
    }
    #[derive(Debug, PartialEq, serde::Serialize)]
    #[serde(rename_all = "kebab-case")]
    pub struct DiscoverParams {
        pub request: DiscoveryRequest,
        pub credentials: Vec<CredentialBinding>,
    }
    impl Decode for DiscoverParams {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let mut fields = Object::read(raw)?;
            let record = Self {
                request: fields.take("request")?,
                credentials: fields.take("credentials")?,
            };
            fields.finish()?;
            Ok(record)
        }
    }
    pub type DiscoverReply = Outcome<(), PluginError>;
    impl super::Call for DiscoverParams {
        const METHOD: super::Method = super::Method::InputPluginDiscover;
        type Reply = DiscoverReply;
    }
    #[derive(Debug, PartialEq, serde::Serialize)]
    #[serde(rename_all = "kebab-case")]
    pub struct AcquireParams {
        pub item: DiscoveredItem,
        pub options: AcquisitionOptions,
        pub request: AcquisitionRequest,
    }
    impl Decode for AcquireParams {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let mut fields = Object::read(raw)?;
            let record = Self {
                item: fields.take("item")?,
                options: fields.take("options")?,
                request: fields.take("request")?,
            };
            fields.finish()?;
            Ok(record)
        }
    }
    pub type AcquireReply = Outcome<AcquisitionResult, PluginError>;
    impl super::Call for AcquireParams {
        const METHOD: super::Method = super::Method::InputPluginAcquire;
        type Reply = AcquireReply;
    }
}
pub mod broadcast_host {
    use super::io_host::ByteStream;
    use super::io_host::PluginMetadata;
    use super::io_host::PreservedAsset;
    use super::io_host::StreamError;
    use crate::rpc::codegen::*;
    #[derive(Debug, PartialEq, serde::Serialize)]
    #[serde(rename_all = "kebab-case")]
    pub struct Item {
        pub id: String,
        pub assets: Vec<PreservedAsset>,
        pub metadata: Vec<PluginMetadata>,
    }
    impl Decode for Item {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let mut fields = Object::read(raw)?;
            let record = Self {
                id: fields.take("id")?,
                assets: fields.take("assets")?,
                metadata: fields.take("metadata")?,
            };
            fields.finish()?;
            Ok(record)
        }
    }
    #[derive(Debug, PartialEq, serde::Serialize)]
    #[serde(rename_all = "kebab-case")]
    pub struct PublishedFile {
        pub item_id: Option<String>,
        pub asset_id: Option<String>,
        pub relative_path: String,
    }
    impl Decode for PublishedFile {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let mut fields = Object::read(raw)?;
            let record = Self {
                item_id: fields.take("item-id")?,
                asset_id: fields.take("asset-id")?,
                relative_path: fields.take("relative-path")?,
            };
            fields.finish()?;
            Ok(record)
        }
    }
    #[derive(Debug, PartialEq)]
    pub enum CollectionReadError {
        Rejected,
        LimitExceeded,
        Unavailable(String),
        Failed(String),
    }
    impl serde::Serialize for CollectionReadError {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
            match self {
                Self::Rejected => serializer.serialize_str("rejected"),
                Self::LimitExceeded => serializer.serialize_str("limit-exceeded"),
                Self::Unavailable(value) => Tagged {
                    tag: "unavailable",
                    value,
                }
                .serialize(serializer),
                Self::Failed(value) => Tagged {
                    tag: "failed",
                    value,
                }
                .serialize(serializer),
            }
        }
    }
    impl Decode for CollectionReadError {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let case = Case::read(raw)?;
            match (case.tag.as_str(), case.value) {
                ("rejected", None) => Ok(Self::Rejected),
                ("limit-exceeded", None) => Ok(Self::LimitExceeded),
                ("unavailable", Some(value)) => Ok(Self::Unavailable(Decode::read(value)?)),
                ("failed", Some(value)) => Ok(Self::Failed(Decode::read(value)?)),
                _ => Err(DecodeError::invalid("Invalid CollectionReadError case")),
            }
        }
    }
    #[derive(Debug, PartialEq)]
    pub enum PublicationReportError {
        Rejected,
        LimitExceeded,
        Failed(String),
    }
    impl serde::Serialize for PublicationReportError {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
            match self {
                Self::Rejected => serializer.serialize_str("rejected"),
                Self::LimitExceeded => serializer.serialize_str("limit-exceeded"),
                Self::Failed(value) => Tagged {
                    tag: "failed",
                    value,
                }
                .serialize(serializer),
            }
        }
    }
    impl Decode for PublicationReportError {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let case = Case::read(raw)?;
            match (case.tag.as_str(), case.value) {
                ("rejected", None) => Ok(Self::Rejected),
                ("limit-exceeded", None) => Ok(Self::LimitExceeded),
                ("failed", Some(value)) => Ok(Self::Failed(Decode::read(value)?)),
                _ => Err(DecodeError::invalid("Invalid PublicationReportError case")),
            }
        }
    }
    #[derive(Debug, PartialEq)]
    pub enum ItemCollectionResource {}
    impl Resource for ItemCollectionResource {
        const KIND: super::ResourceKind = super::ResourceKind::BroadcastHostItemCollection;
    }
    pub type ItemCollection = Handle<ItemCollectionResource>;
    #[derive(Debug, PartialEq)]
    pub enum PublicationReporterResource {}
    impl Resource for PublicationReporterResource {
        const KIND: super::ResourceKind = super::ResourceKind::BroadcastHostPublicationReporter;
    }
    pub type PublicationReporter = Handle<PublicationReporterResource>;
    #[derive(Debug, PartialEq, serde::Serialize)]
    #[serde(rename_all = "kebab-case")]
    pub struct OpenAssetParams {
        pub reference: String,
        pub offset: DecimalU64,
        pub length: Option<DecimalU64>,
    }
    impl Decode for OpenAssetParams {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let mut fields = Object::read(raw)?;
            let record = Self {
                reference: fields.take("reference")?,
                offset: fields.take("offset")?,
                length: fields.take("length")?,
            };
            fields.finish()?;
            Ok(record)
        }
    }
    pub type OpenAssetReply = Outcome<ByteStream, StreamError>;
    impl super::Call for OpenAssetParams {
        const METHOD: super::Method = super::Method::BroadcastHostOpenAsset;
        type Reply = OpenAssetReply;
    }
    #[derive(Debug, PartialEq, serde::Serialize)]
    #[serde(rename_all = "kebab-case")]
    pub struct ItemCollectionNextParams {
        #[serde(rename = "self")]
        pub receiver: Borrowed<ItemCollection>,
        pub max_items: u32,
    }
    impl Decode for ItemCollectionNextParams {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let mut fields = Object::read(raw)?;
            let record = Self {
                receiver: fields.take("self")?,
                max_items: fields.take("max-items")?,
            };
            fields.finish()?;
            Ok(record)
        }
    }
    pub type ItemCollectionNextReply = Outcome<Option<Vec<Item>>, CollectionReadError>;
    impl super::Call for ItemCollectionNextParams {
        const METHOD: super::Method = super::Method::BroadcastHostItemCollectionNext;
        type Reply = ItemCollectionNextReply;
    }
    #[derive(Debug, PartialEq, serde::Serialize)]
    #[serde(rename_all = "kebab-case")]
    pub struct PublicationReporterReportFilesParams {
        #[serde(rename = "self")]
        pub receiver: Borrowed<PublicationReporter>,
        pub files: Vec<PublishedFile>,
    }
    impl Decode for PublicationReporterReportFilesParams {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let mut fields = Object::read(raw)?;
            let record = Self {
                receiver: fields.take("self")?,
                files: fields.take("files")?,
            };
            fields.finish()?;
            Ok(record)
        }
    }
    pub type PublicationReporterReportFilesReply = Outcome<(), PublicationReportError>;
    impl super::Call for PublicationReporterReportFilesParams {
        const METHOD: super::Method = super::Method::BroadcastHostPublicationReporterReportFiles;
        type Reply = PublicationReporterReportFilesReply;
    }
    #[derive(Debug, PartialEq, serde::Serialize)]
    #[serde(rename_all = "kebab-case")]
    pub struct PublicationReporterReportDestinationMetadataParams {
        #[serde(rename = "self")]
        pub receiver: Borrowed<PublicationReporter>,
        pub metadata: Vec<PluginMetadata>,
    }
    impl Decode for PublicationReporterReportDestinationMetadataParams {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let mut fields = Object::read(raw)?;
            let record = Self {
                receiver: fields.take("self")?,
                metadata: fields.take("metadata")?,
            };
            fields.finish()?;
            Ok(record)
        }
    }
    pub type PublicationReporterReportDestinationMetadataReply =
        Outcome<(), PublicationReportError>;
    impl super::Call for PublicationReporterReportDestinationMetadataParams {
        const METHOD: super::Method =
            super::Method::BroadcastHostPublicationReporterReportDestinationMetadata;
        type Reply = PublicationReporterReportDestinationMetadataReply;
    }
}
pub mod broadcast_plugin {
    use super::broadcast_host::ItemCollection;
    use super::broadcast_host::PublicationReporter;
    use super::io_host::CredentialBinding;
    use super::io_host::StagedArtifact;
    use super::plugin_types::PluginErrorDetail;
    use crate::rpc::codegen::*;
    #[derive(Debug, PartialEq, serde::Serialize)]
    #[serde(rename_all = "kebab-case")]
    pub struct Choice {
        pub value: String,
        pub label: String,
    }
    impl Decode for Choice {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let mut fields = Object::read(raw)?;
            let record = Self {
                value: fields.take("value")?,
                label: fields.take("label")?,
            };
            fields.finish()?;
            Ok(record)
        }
    }
    #[derive(Debug, PartialEq, serde::Serialize)]
    #[serde(rename_all = "kebab-case")]
    pub struct DestinationConfiguration {
        pub settings: Vec<Setting>,
    }
    impl Decode for DestinationConfiguration {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let mut fields = Object::read(raw)?;
            let record = Self {
                settings: fields.take("settings")?,
            };
            fields.finish()?;
            Ok(record)
        }
    }
    #[derive(Debug, PartialEq, serde::Serialize)]
    #[serde(rename_all = "kebab-case")]
    pub struct OperationRequest {
        pub name: String,
        pub settings: Vec<Setting>,
        pub payload: Vec<Setting>,
    }
    impl Decode for OperationRequest {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let mut fields = Object::read(raw)?;
            let record = Self {
                name: fields.take("name")?,
                settings: fields.take("settings")?,
                payload: fields.take("payload")?,
            };
            fields.finish()?;
            Ok(record)
        }
    }
    #[derive(Debug, PartialEq, serde::Serialize)]
    #[serde(rename_all = "kebab-case")]
    pub struct OperationResult {
        pub choices: Vec<Choice>,
        pub values: Vec<Setting>,
    }
    impl Decode for OperationResult {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let mut fields = Object::read(raw)?;
            let record = Self {
                choices: fields.take("choices")?,
                values: fields.take("values")?,
            };
            fields.finish()?;
            Ok(record)
        }
    }
    #[derive(Debug, PartialEq, serde::Serialize)]
    #[serde(rename_all = "kebab-case")]
    pub struct Publication {
        pub artifact: Option<StagedArtifact>,
        pub files: FileReportStatus,
    }
    impl Decode for Publication {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let mut fields = Object::read(raw)?;
            let record = Self {
                artifact: fields.take("artifact")?,
                files: fields.take("files")?,
            };
            fields.finish()?;
            Ok(record)
        }
    }
    #[derive(Debug, PartialEq, serde::Serialize)]
    #[serde(rename_all = "kebab-case")]
    pub struct PublishRequest {
        pub collection: ItemCollection,
        pub reporter: PublicationReporter,
        pub maximum_report_records_per_batch: u32,
    }
    impl Decode for PublishRequest {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let mut fields = Object::read(raw)?;
            let record = Self {
                collection: fields.take("collection")?,
                reporter: fields.take("reporter")?,
                maximum_report_records_per_batch: fields
                    .take("maximum-report-records-per-batch")?,
            };
            fields.finish()?;
            Ok(record)
        }
    }
    #[derive(Debug, PartialEq, serde::Serialize)]
    #[serde(rename_all = "kebab-case")]
    pub struct Setting {
        pub key: String,
        pub value: OptionValue,
    }
    impl Decode for Setting {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let mut fields = Object::read(raw)?;
            let record = Self {
                key: fields.take("key")?,
                value: fields.take("value")?,
            };
            fields.finish()?;
            Ok(record)
        }
    }
    #[derive(Debug, PartialEq)]
    pub enum OptionValue {
        Boolean(bool),
        Number(DecimalI64),
        Text(String),
    }
    impl serde::Serialize for OptionValue {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
            match self {
                Self::Boolean(value) => Tagged {
                    tag: "boolean",
                    value,
                }
                .serialize(serializer),
                Self::Number(value) => Tagged {
                    tag: "number",
                    value,
                }
                .serialize(serializer),
                Self::Text(value) => Tagged { tag: "text", value }.serialize(serializer),
            }
        }
    }
    impl Decode for OptionValue {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let case = Case::read(raw)?;
            match (case.tag.as_str(), case.value) {
                ("boolean", Some(value)) => Ok(Self::Boolean(Decode::read(value)?)),
                ("number", Some(value)) => Ok(Self::Number(Decode::read(value)?)),
                ("text", Some(value)) => Ok(Self::Text(Decode::read(value)?)),
                _ => Err(DecodeError::invalid("Invalid OptionValue case")),
            }
        }
    }
    #[derive(Debug, PartialEq)]
    pub enum PluginError {
        Unsupported(PluginErrorDetail),
        NotFound(PluginErrorDetail),
        Authentication(PluginErrorDetail),
        RateLimited(PluginErrorDetail),
        Unavailable(PluginErrorDetail),
        InvalidData(PluginErrorDetail),
        Failed(PluginErrorDetail),
    }
    impl serde::Serialize for PluginError {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
            match self {
                Self::Unsupported(value) => Tagged {
                    tag: "unsupported",
                    value,
                }
                .serialize(serializer),
                Self::NotFound(value) => Tagged {
                    tag: "not-found",
                    value,
                }
                .serialize(serializer),
                Self::Authentication(value) => Tagged {
                    tag: "authentication",
                    value,
                }
                .serialize(serializer),
                Self::RateLimited(value) => Tagged {
                    tag: "rate-limited",
                    value,
                }
                .serialize(serializer),
                Self::Unavailable(value) => Tagged {
                    tag: "unavailable",
                    value,
                }
                .serialize(serializer),
                Self::InvalidData(value) => Tagged {
                    tag: "invalid-data",
                    value,
                }
                .serialize(serializer),
                Self::Failed(value) => Tagged {
                    tag: "failed",
                    value,
                }
                .serialize(serializer),
            }
        }
    }
    impl Decode for PluginError {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let case = Case::read(raw)?;
            match (case.tag.as_str(), case.value) {
                ("unsupported", Some(value)) => Ok(Self::Unsupported(Decode::read(value)?)),
                ("not-found", Some(value)) => Ok(Self::NotFound(Decode::read(value)?)),
                ("authentication", Some(value)) => Ok(Self::Authentication(Decode::read(value)?)),
                ("rate-limited", Some(value)) => Ok(Self::RateLimited(Decode::read(value)?)),
                ("unavailable", Some(value)) => Ok(Self::Unavailable(Decode::read(value)?)),
                ("invalid-data", Some(value)) => Ok(Self::InvalidData(Decode::read(value)?)),
                ("failed", Some(value)) => Ok(Self::Failed(Decode::read(value)?)),
                _ => Err(DecodeError::invalid("Invalid PluginError case")),
            }
        }
    }
    #[derive(Debug, PartialEq)]
    pub enum FileReportStatus {
        NotApplicable,
        Complete,
    }
    impl serde::Serialize for FileReportStatus {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
            match self {
                Self::NotApplicable => serializer.serialize_str("not-applicable"),
                Self::Complete => serializer.serialize_str("complete"),
            }
        }
    }
    impl Decode for FileReportStatus {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let case = Case::read(raw)?;
            match (case.tag.as_str(), case.value) {
                ("not-applicable", None) => Ok(Self::NotApplicable),
                ("complete", None) => Ok(Self::Complete),
                _ => Err(DecodeError::invalid("Invalid FileReportStatus case")),
            }
        }
    }
    #[derive(Debug, PartialEq, serde::Serialize)]
    #[serde(rename_all = "kebab-case")]
    pub struct PublishParams {
        pub request: PublishRequest,
        pub configuration: DestinationConfiguration,
        pub credentials: Vec<CredentialBinding>,
    }
    impl Decode for PublishParams {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let mut fields = Object::read(raw)?;
            let record = Self {
                request: fields.take("request")?,
                configuration: fields.take("configuration")?,
                credentials: fields.take("credentials")?,
            };
            fields.finish()?;
            Ok(record)
        }
    }
    pub type PublishReply = Outcome<Publication, PluginError>;
    impl super::Call for PublishParams {
        const METHOD: super::Method = super::Method::BroadcastPluginPublish;
        type Reply = PublishReply;
    }
    #[derive(Debug, PartialEq, serde::Serialize)]
    #[serde(rename_all = "kebab-case")]
    pub struct OperationParams {
        pub request: OperationRequest,
        pub credentials: Vec<CredentialBinding>,
    }
    impl Decode for OperationParams {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let mut fields = Object::read(raw)?;
            let record = Self {
                request: fields.take("request")?,
                credentials: fields.take("credentials")?,
            };
            fields.finish()?;
            Ok(record)
        }
    }
    pub type OperationReply = Outcome<OperationResult, PluginError>;
    impl super::Call for OperationParams {
        const METHOD: super::Method = super::Method::BroadcastPluginOperation;
        type Reply = OperationReply;
    }
}
pub mod enrichment_host {
    use super::io_host::ByteStream;
    use super::io_host::PluginMetadata;
    use super::io_host::PreservedAsset;
    use crate::rpc::codegen::*;
    #[derive(Debug, PartialEq, serde::Serialize)]
    #[serde(rename_all = "kebab-case")]
    pub struct ItemContext {
        pub item_id: String,
        pub assets: Vec<PreservedAsset>,
        pub metadata: Vec<PluginMetadata>,
    }
    impl Decode for ItemContext {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let mut fields = Object::read(raw)?;
            let record = Self {
                item_id: fields.take("item-id")?,
                assets: fields.take("assets")?,
                metadata: fields.take("metadata")?,
            };
            fields.finish()?;
            Ok(record)
        }
    }
    #[derive(Debug, PartialEq)]
    pub enum AssetError {
        Denied,
        Missing,
        Failed(String),
    }
    impl serde::Serialize for AssetError {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
            match self {
                Self::Denied => serializer.serialize_str("denied"),
                Self::Missing => serializer.serialize_str("missing"),
                Self::Failed(value) => Tagged {
                    tag: "failed",
                    value,
                }
                .serialize(serializer),
            }
        }
    }
    impl Decode for AssetError {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let case = Case::read(raw)?;
            match (case.tag.as_str(), case.value) {
                ("denied", None) => Ok(Self::Denied),
                ("missing", None) => Ok(Self::Missing),
                ("failed", Some(value)) => Ok(Self::Failed(Decode::read(value)?)),
                _ => Err(DecodeError::invalid("Invalid AssetError case")),
            }
        }
    }
    #[derive(Debug, PartialEq, serde::Serialize)]
    #[serde(rename_all = "kebab-case")]
    pub struct OpenAssetParams {
        pub reference: String,
        pub offset: DecimalU64,
        pub length: Option<DecimalU64>,
    }
    impl Decode for OpenAssetParams {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let mut fields = Object::read(raw)?;
            let record = Self {
                reference: fields.take("reference")?,
                offset: fields.take("offset")?,
                length: fields.take("length")?,
            };
            fields.finish()?;
            Ok(record)
        }
    }
    pub type OpenAssetReply = Outcome<ByteStream, AssetError>;
    impl super::Call for OpenAssetParams {
        const METHOD: super::Method = super::Method::EnrichmentHostOpenAsset;
        type Reply = OpenAssetReply;
    }
}
pub mod enrichment_plugin {
    use super::enrichment_host::ItemContext;
    use super::io_host::CredentialBinding;
    use super::io_host::PluginMetadata;
    use super::io_host::StagedArtifact;
    use super::plugin_types::PluginErrorDetail;
    use crate::rpc::codegen::*;
    #[derive(Debug, PartialEq, serde::Serialize)]
    #[serde(rename_all = "kebab-case")]
    pub struct Capability {
        pub id: String,
        pub revision: String,
        pub options: Vec<ConfigurationOption>,
    }
    impl Decode for Capability {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let mut fields = Object::read(raw)?;
            let record = Self {
                id: fields.take("id")?,
                revision: fields.take("revision")?,
                options: fields.take("options")?,
            };
            fields.finish()?;
            Ok(record)
        }
    }
    #[derive(Debug, PartialEq, serde::Serialize)]
    #[serde(rename_all = "kebab-case")]
    pub struct ConfigurationChoice {
        pub value: String,
        pub label: String,
    }
    impl Decode for ConfigurationChoice {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let mut fields = Object::read(raw)?;
            let record = Self {
                value: fields.take("value")?,
                label: fields.take("label")?,
            };
            fields.finish()?;
            Ok(record)
        }
    }
    #[derive(Debug, PartialEq, serde::Serialize)]
    #[serde(rename_all = "kebab-case")]
    pub struct ConfigurationOption {
        pub key: String,
        pub label: String,
        pub required: bool,
        pub choices: Vec<ConfigurationChoice>,
    }
    impl Decode for ConfigurationOption {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let mut fields = Object::read(raw)?;
            let record = Self {
                key: fields.take("key")?,
                label: fields.take("label")?,
                required: fields.take("required")?,
                choices: fields.take("choices")?,
            };
            fields.finish()?;
            Ok(record)
        }
    }
    #[derive(Debug, PartialEq, serde::Serialize)]
    #[serde(rename_all = "kebab-case")]
    pub struct ConfigurationValue {
        pub key: String,
        pub value: String,
    }
    impl Decode for ConfigurationValue {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let mut fields = Object::read(raw)?;
            let record = Self {
                key: fields.take("key")?,
                value: fields.take("value")?,
            };
            fields.finish()?;
            Ok(record)
        }
    }
    #[derive(Debug, PartialEq, serde::Serialize)]
    #[serde(rename_all = "kebab-case")]
    pub struct DerivedAsset {
        pub artifact: StagedArtifact,
        pub derived_from: Vec<String>,
        pub activity: String,
        pub activity_version: String,
    }
    impl Decode for DerivedAsset {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let mut fields = Object::read(raw)?;
            let record = Self {
                artifact: fields.take("artifact")?,
                derived_from: fields.take("derived-from")?,
                activity: fields.take("activity")?,
                activity_version: fields.take("activity-version")?,
            };
            fields.finish()?;
            Ok(record)
        }
    }
    #[derive(Debug, PartialEq, serde::Serialize)]
    #[serde(rename_all = "kebab-case")]
    pub struct EnrichmentResult {
        pub metadata: Vec<PluginMetadata>,
        pub assets: Vec<DerivedAsset>,
    }
    impl Decode for EnrichmentResult {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let mut fields = Object::read(raw)?;
            let record = Self {
                metadata: fields.take("metadata")?,
                assets: fields.take("assets")?,
            };
            fields.finish()?;
            Ok(record)
        }
    }
    #[derive(Debug, PartialEq)]
    pub enum PluginError {
        Unsupported(PluginErrorDetail),
        NotFound(PluginErrorDetail),
        Authentication(PluginErrorDetail),
        RateLimited(PluginErrorDetail),
        Unavailable(PluginErrorDetail),
        InvalidConfiguration(PluginErrorDetail),
        InvalidData(PluginErrorDetail),
        Failed(PluginErrorDetail),
    }
    impl serde::Serialize for PluginError {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
            match self {
                Self::Unsupported(value) => Tagged {
                    tag: "unsupported",
                    value,
                }
                .serialize(serializer),
                Self::NotFound(value) => Tagged {
                    tag: "not-found",
                    value,
                }
                .serialize(serializer),
                Self::Authentication(value) => Tagged {
                    tag: "authentication",
                    value,
                }
                .serialize(serializer),
                Self::RateLimited(value) => Tagged {
                    tag: "rate-limited",
                    value,
                }
                .serialize(serializer),
                Self::Unavailable(value) => Tagged {
                    tag: "unavailable",
                    value,
                }
                .serialize(serializer),
                Self::InvalidConfiguration(value) => Tagged {
                    tag: "invalid-configuration",
                    value,
                }
                .serialize(serializer),
                Self::InvalidData(value) => Tagged {
                    tag: "invalid-data",
                    value,
                }
                .serialize(serializer),
                Self::Failed(value) => Tagged {
                    tag: "failed",
                    value,
                }
                .serialize(serializer),
            }
        }
    }
    impl Decode for PluginError {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let case = Case::read(raw)?;
            match (case.tag.as_str(), case.value) {
                ("unsupported", Some(value)) => Ok(Self::Unsupported(Decode::read(value)?)),
                ("not-found", Some(value)) => Ok(Self::NotFound(Decode::read(value)?)),
                ("authentication", Some(value)) => Ok(Self::Authentication(Decode::read(value)?)),
                ("rate-limited", Some(value)) => Ok(Self::RateLimited(Decode::read(value)?)),
                ("unavailable", Some(value)) => Ok(Self::Unavailable(Decode::read(value)?)),
                ("invalid-configuration", Some(value)) => {
                    Ok(Self::InvalidConfiguration(Decode::read(value)?))
                }
                ("invalid-data", Some(value)) => Ok(Self::InvalidData(Decode::read(value)?)),
                ("failed", Some(value)) => Ok(Self::Failed(Decode::read(value)?)),
                _ => Err(DecodeError::invalid("Invalid PluginError case")),
            }
        }
    }
    #[derive(Debug, PartialEq, serde::Serialize)]
    #[serde(rename_all = "kebab-case")]
    pub struct CapabilitiesParams {
        pub context: ItemContext,
    }
    impl Decode for CapabilitiesParams {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let mut fields = Object::read(raw)?;
            let record = Self {
                context: fields.take("context")?,
            };
            fields.finish()?;
            Ok(record)
        }
    }
    pub type CapabilitiesReply = Vec<Capability>;
    impl super::Call for CapabilitiesParams {
        const METHOD: super::Method = super::Method::EnrichmentPluginCapabilities;
        type Reply = CapabilitiesReply;
    }
    #[derive(Debug, PartialEq, serde::Serialize)]
    #[serde(rename_all = "kebab-case")]
    pub struct EnrichParams {
        pub context: ItemContext,
        pub capability_id: String,
        pub capability_revision: String,
        pub configuration: Vec<ConfigurationValue>,
        pub credentials: Vec<CredentialBinding>,
    }
    impl Decode for EnrichParams {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let mut fields = Object::read(raw)?;
            let record = Self {
                context: fields.take("context")?,
                capability_id: fields.take("capability-id")?,
                capability_revision: fields.take("capability-revision")?,
                configuration: fields.take("configuration")?,
                credentials: fields.take("credentials")?,
            };
            fields.finish()?;
            Ok(record)
        }
    }
    pub type EnrichReply = Outcome<EnrichmentResult, PluginError>;
    impl super::Call for EnrichParams {
        const METHOD: super::Method = super::Method::EnrichmentPluginEnrich;
        type Reply = EnrichReply;
    }
}
pub mod collection_export_plugin {
    use super::plugin_types::PluginErrorDetail;
    use crate::rpc::codegen::*;
    #[derive(Debug, PartialEq, serde::Serialize)]
    #[serde(rename_all = "kebab-case")]
    pub struct Collection {
        pub title: Option<String>,
        pub entries: Vec<CollectionEntry>,
    }
    impl Decode for Collection {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let mut fields = Object::read(raw)?;
            let record = Self {
                title: fields.take("title")?,
                entries: fields.take("entries")?,
            };
            fields.finish()?;
            Ok(record)
        }
    }
    #[derive(Debug, PartialEq, serde::Serialize)]
    #[serde(rename_all = "kebab-case")]
    pub struct CollectionEntry {
        pub reference: String,
        pub title: Option<String>,
    }
    impl Decode for CollectionEntry {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let mut fields = Object::read(raw)?;
            let record = Self {
                reference: fields.take("reference")?,
                title: fields.take("title")?,
            };
            fields.finish()?;
            Ok(record)
        }
    }
    #[derive(Debug, PartialEq, serde::Serialize)]
    #[serde(rename_all = "kebab-case")]
    pub struct ExportedArtifact {
        pub filename: String,
        pub media_type: String,
        pub contents: Vec<u8>,
    }
    impl Decode for ExportedArtifact {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let mut fields = Object::read(raw)?;
            let record = Self {
                filename: fields.take("filename")?,
                media_type: fields.take("media-type")?,
                contents: fields.take("contents")?,
            };
            fields.finish()?;
            Ok(record)
        }
    }
    #[derive(Debug, PartialEq, serde::Serialize)]
    #[serde(rename_all = "kebab-case")]
    pub struct Setting {
        pub key: String,
        pub value: OptionValue,
    }
    impl Decode for Setting {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let mut fields = Object::read(raw)?;
            let record = Self {
                key: fields.take("key")?,
                value: fields.take("value")?,
            };
            fields.finish()?;
            Ok(record)
        }
    }
    #[derive(Debug, PartialEq)]
    pub enum OptionValue {
        Boolean(bool),
        Number(DecimalI64),
        Text(String),
    }
    impl serde::Serialize for OptionValue {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
            match self {
                Self::Boolean(value) => Tagged {
                    tag: "boolean",
                    value,
                }
                .serialize(serializer),
                Self::Number(value) => Tagged {
                    tag: "number",
                    value,
                }
                .serialize(serializer),
                Self::Text(value) => Tagged { tag: "text", value }.serialize(serializer),
            }
        }
    }
    impl Decode for OptionValue {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let case = Case::read(raw)?;
            match (case.tag.as_str(), case.value) {
                ("boolean", Some(value)) => Ok(Self::Boolean(Decode::read(value)?)),
                ("number", Some(value)) => Ok(Self::Number(Decode::read(value)?)),
                ("text", Some(value)) => Ok(Self::Text(Decode::read(value)?)),
                _ => Err(DecodeError::invalid("Invalid OptionValue case")),
            }
        }
    }
    #[derive(Debug, PartialEq)]
    pub enum PluginError {
        Unsupported(PluginErrorDetail),
        NotFound(PluginErrorDetail),
        Authentication(PluginErrorDetail),
        RateLimited(PluginErrorDetail),
        Unavailable(PluginErrorDetail),
        InvalidData(PluginErrorDetail),
        LimitExceeded(PluginErrorDetail),
        Failed(PluginErrorDetail),
    }
    impl serde::Serialize for PluginError {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
            match self {
                Self::Unsupported(value) => Tagged {
                    tag: "unsupported",
                    value,
                }
                .serialize(serializer),
                Self::NotFound(value) => Tagged {
                    tag: "not-found",
                    value,
                }
                .serialize(serializer),
                Self::Authentication(value) => Tagged {
                    tag: "authentication",
                    value,
                }
                .serialize(serializer),
                Self::RateLimited(value) => Tagged {
                    tag: "rate-limited",
                    value,
                }
                .serialize(serializer),
                Self::Unavailable(value) => Tagged {
                    tag: "unavailable",
                    value,
                }
                .serialize(serializer),
                Self::InvalidData(value) => Tagged {
                    tag: "invalid-data",
                    value,
                }
                .serialize(serializer),
                Self::LimitExceeded(value) => Tagged {
                    tag: "limit-exceeded",
                    value,
                }
                .serialize(serializer),
                Self::Failed(value) => Tagged {
                    tag: "failed",
                    value,
                }
                .serialize(serializer),
            }
        }
    }
    impl Decode for PluginError {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let case = Case::read(raw)?;
            match (case.tag.as_str(), case.value) {
                ("unsupported", Some(value)) => Ok(Self::Unsupported(Decode::read(value)?)),
                ("not-found", Some(value)) => Ok(Self::NotFound(Decode::read(value)?)),
                ("authentication", Some(value)) => Ok(Self::Authentication(Decode::read(value)?)),
                ("rate-limited", Some(value)) => Ok(Self::RateLimited(Decode::read(value)?)),
                ("unavailable", Some(value)) => Ok(Self::Unavailable(Decode::read(value)?)),
                ("invalid-data", Some(value)) => Ok(Self::InvalidData(Decode::read(value)?)),
                ("limit-exceeded", Some(value)) => Ok(Self::LimitExceeded(Decode::read(value)?)),
                ("failed", Some(value)) => Ok(Self::Failed(Decode::read(value)?)),
                _ => Err(DecodeError::invalid("Invalid PluginError case")),
            }
        }
    }
    #[derive(Debug, PartialEq, serde::Serialize)]
    #[serde(rename_all = "kebab-case")]
    pub struct ExportCollectionParams {
        pub exporter: String,
        pub collection: Collection,
        pub options: Vec<Setting>,
    }
    impl Decode for ExportCollectionParams {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let mut fields = Object::read(raw)?;
            let record = Self {
                exporter: fields.take("exporter")?,
                collection: fields.take("collection")?,
                options: fields.take("options")?,
            };
            fields.finish()?;
            Ok(record)
        }
    }
    pub type ExportCollectionReply = Outcome<ExportedArtifact, PluginError>;
    impl super::Call for ExportCollectionParams {
        const METHOD: super::Method = super::Method::CollectionExportPluginExportCollection;
        type Reply = ExportCollectionReply;
    }
}
pub mod http_host {
    use super::io_host::ByteStream;
    use super::io_host::CredentialReference;
    use crate::rpc::codegen::*;
    #[derive(Debug, PartialEq, serde::Serialize)]
    #[serde(rename_all = "kebab-case")]
    pub struct HttpHeader {
        pub name: String,
        pub value: String,
    }
    impl Decode for HttpHeader {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let mut fields = Object::read(raw)?;
            let record = Self {
                name: fields.take("name")?,
                value: fields.take("value")?,
            };
            fields.finish()?;
            Ok(record)
        }
    }
    #[derive(Debug, PartialEq, serde::Serialize)]
    #[serde(rename_all = "kebab-case")]
    pub struct HttpRequest {
        pub method: String,
        pub url: String,
        pub credential: Option<CredentialReference>,
        pub headers: Vec<HttpHeader>,
        pub body: Option<ByteStream>,
    }
    impl Decode for HttpRequest {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let mut fields = Object::read(raw)?;
            let record = Self {
                method: fields.take("method")?,
                url: fields.take("url")?,
                credential: fields.take("credential")?,
                headers: fields.take("headers")?,
                body: fields.take("body")?,
            };
            fields.finish()?;
            Ok(record)
        }
    }
    #[derive(Debug, PartialEq, serde::Serialize)]
    #[serde(rename_all = "kebab-case")]
    pub struct HttpResponse {
        pub status: u16,
        pub headers: Vec<HttpHeader>,
        pub body: ByteStream,
    }
    impl Decode for HttpResponse {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let mut fields = Object::read(raw)?;
            let record = Self {
                status: fields.take("status")?,
                headers: fields.take("headers")?,
                body: fields.take("body")?,
            };
            fields.finish()?;
            Ok(record)
        }
    }
    #[derive(Debug, PartialEq)]
    pub enum HttpError {
        Denied,
        CredentialUnavailable,
        AuthenticationRejected,
        RateLimited,
        BodyFailed(String),
        Unavailable(String),
        Failed(String),
    }
    impl serde::Serialize for HttpError {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
            match self {
                Self::Denied => serializer.serialize_str("denied"),
                Self::CredentialUnavailable => serializer.serialize_str("credential-unavailable"),
                Self::AuthenticationRejected => serializer.serialize_str("authentication-rejected"),
                Self::RateLimited => serializer.serialize_str("rate-limited"),
                Self::BodyFailed(value) => Tagged {
                    tag: "body-failed",
                    value,
                }
                .serialize(serializer),
                Self::Unavailable(value) => Tagged {
                    tag: "unavailable",
                    value,
                }
                .serialize(serializer),
                Self::Failed(value) => Tagged {
                    tag: "failed",
                    value,
                }
                .serialize(serializer),
            }
        }
    }
    impl Decode for HttpError {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let case = Case::read(raw)?;
            match (case.tag.as_str(), case.value) {
                ("denied", None) => Ok(Self::Denied),
                ("credential-unavailable", None) => Ok(Self::CredentialUnavailable),
                ("authentication-rejected", None) => Ok(Self::AuthenticationRejected),
                ("rate-limited", None) => Ok(Self::RateLimited),
                ("body-failed", Some(value)) => Ok(Self::BodyFailed(Decode::read(value)?)),
                ("unavailable", Some(value)) => Ok(Self::Unavailable(Decode::read(value)?)),
                ("failed", Some(value)) => Ok(Self::Failed(Decode::read(value)?)),
                _ => Err(DecodeError::invalid("Invalid HttpError case")),
            }
        }
    }
    #[derive(Debug, PartialEq)]
    pub enum HttpClientResource {}
    impl Resource for HttpClientResource {
        const KIND: super::ResourceKind = super::ResourceKind::HttpHostHttpClient;
    }
    pub type HttpClient = Handle<HttpClientResource>;
    #[derive(Debug, PartialEq, serde::Serialize)]
    #[serde(rename_all = "kebab-case")]
    pub struct OpenHttpClientParams {}
    impl Decode for OpenHttpClientParams {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let fields = Object::read(raw)?;
            let record = Self {};
            fields.finish()?;
            Ok(record)
        }
    }
    pub type OpenHttpClientReply = HttpClient;
    impl super::Call for OpenHttpClientParams {
        const METHOD: super::Method = super::Method::HttpHostOpenHttpClient;
        type Reply = OpenHttpClientReply;
    }
    #[derive(Debug, PartialEq, serde::Serialize)]
    #[serde(rename_all = "kebab-case")]
    pub struct HttpClientRequestParams {
        #[serde(rename = "self")]
        pub receiver: Borrowed<HttpClient>,
        pub request: HttpRequest,
    }
    impl Decode for HttpClientRequestParams {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let mut fields = Object::read(raw)?;
            let record = Self {
                receiver: fields.take("self")?,
                request: fields.take("request")?,
            };
            fields.finish()?;
            Ok(record)
        }
    }
    pub type HttpClientRequestReply = Outcome<HttpResponse, HttpError>;
    impl super::Call for HttpClientRequestParams {
        const METHOD: super::Method = super::Method::HttpHostHttpClientRequest;
        type Reply = HttpClientRequestReply;
    }
}
pub mod io_host {
    use crate::rpc::codegen::*;
    #[derive(Debug, PartialEq, serde::Serialize)]
    #[serde(rename_all = "kebab-case")]
    pub struct CredentialBinding {
        pub name: String,
        pub reference: CredentialReference,
    }
    impl Decode for CredentialBinding {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let mut fields = Object::read(raw)?;
            let record = Self {
                name: fields.take("name")?,
                reference: fields.take("reference")?,
            };
            fields.finish()?;
            Ok(record)
        }
    }
    #[derive(Debug, PartialEq, serde::Serialize)]
    #[serde(rename_all = "kebab-case")]
    pub struct CredentialReference {
        pub id: String,
    }
    impl Decode for CredentialReference {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let mut fields = Object::read(raw)?;
            let record = Self {
                id: fields.take("id")?,
            };
            fields.finish()?;
            Ok(record)
        }
    }
    #[derive(Debug, PartialEq, serde::Serialize)]
    #[serde(rename_all = "kebab-case")]
    pub struct HelperExit {
        pub code: i32,
        pub output: Option<StagedWriter>,
    }
    impl Decode for HelperExit {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let mut fields = Object::read(raw)?;
            let record = Self {
                code: fields.take("code")?,
                output: fields.take("output")?,
            };
            fields.finish()?;
            Ok(record)
        }
    }
    #[derive(Debug, PartialEq, serde::Serialize)]
    #[serde(rename_all = "kebab-case")]
    pub struct HelperOutput {
        pub channel: HelperOutputStream,
        pub bytes: Vec<u8>,
    }
    impl Decode for HelperOutput {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let mut fields = Object::read(raw)?;
            let record = Self {
                channel: fields.take("channel")?,
                bytes: fields.take("bytes")?,
            };
            fields.finish()?;
            Ok(record)
        }
    }
    #[derive(Debug, PartialEq, serde::Serialize)]
    #[serde(rename_all = "kebab-case")]
    pub struct HelperPollResult {
        pub invocation_cancel_requested: bool,
        pub state: HelperPollState,
    }
    impl Decode for HelperPollResult {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let mut fields = Object::read(raw)?;
            let record = Self {
                invocation_cancel_requested: fields.take("invocation-cancel-requested")?,
                state: fields.take("state")?,
            };
            fields.finish()?;
            Ok(record)
        }
    }
    #[derive(Debug, PartialEq, serde::Serialize)]
    #[serde(rename_all = "kebab-case")]
    pub struct PluginMetadata {
        pub schema: String,
        pub json: String,
    }
    impl Decode for PluginMetadata {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let mut fields = Object::read(raw)?;
            let record = Self {
                schema: fields.take("schema")?,
                json: fields.take("json")?,
            };
            fields.finish()?;
            Ok(record)
        }
    }
    #[derive(Debug, PartialEq, serde::Serialize)]
    #[serde(rename_all = "kebab-case")]
    pub struct PreservedAsset {
        pub id: String,
        pub reference: String,
        pub media_type: Option<String>,
        pub size_bytes: DecimalU64,
        pub metadata: Vec<PluginMetadata>,
    }
    impl Decode for PreservedAsset {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let mut fields = Object::read(raw)?;
            let record = Self {
                id: fields.take("id")?,
                reference: fields.take("reference")?,
                media_type: fields.take("media-type")?,
                size_bytes: fields.take("size-bytes")?,
                metadata: fields.take("metadata")?,
            };
            fields.finish()?;
            Ok(record)
        }
    }
    #[derive(Debug, PartialEq, serde::Serialize)]
    #[serde(rename_all = "kebab-case")]
    pub struct StagedArtifact {
        pub reference: String,
        pub media_type: Option<String>,
        pub size_bytes: DecimalU64,
        pub metadata: Vec<PluginMetadata>,
    }
    impl Decode for StagedArtifact {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let mut fields = Object::read(raw)?;
            let record = Self {
                reference: fields.take("reference")?,
                media_type: fields.take("media-type")?,
                size_bytes: fields.take("size-bytes")?,
                metadata: fields.take("metadata")?,
            };
            fields.finish()?;
            Ok(record)
        }
    }
    #[derive(Debug, PartialEq)]
    pub enum HelperError {
        Denied,
        CredentialDenied,
        CredentialUnavailable,
        InputFailed(String),
        Unavailable(String),
        Failed(String),
    }
    impl serde::Serialize for HelperError {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
            match self {
                Self::Denied => serializer.serialize_str("denied"),
                Self::CredentialDenied => serializer.serialize_str("credential-denied"),
                Self::CredentialUnavailable => serializer.serialize_str("credential-unavailable"),
                Self::InputFailed(value) => Tagged {
                    tag: "input-failed",
                    value,
                }
                .serialize(serializer),
                Self::Unavailable(value) => Tagged {
                    tag: "unavailable",
                    value,
                }
                .serialize(serializer),
                Self::Failed(value) => Tagged {
                    tag: "failed",
                    value,
                }
                .serialize(serializer),
            }
        }
    }
    impl Decode for HelperError {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let case = Case::read(raw)?;
            match (case.tag.as_str(), case.value) {
                ("denied", None) => Ok(Self::Denied),
                ("credential-denied", None) => Ok(Self::CredentialDenied),
                ("credential-unavailable", None) => Ok(Self::CredentialUnavailable),
                ("input-failed", Some(value)) => Ok(Self::InputFailed(Decode::read(value)?)),
                ("unavailable", Some(value)) => Ok(Self::Unavailable(Decode::read(value)?)),
                ("failed", Some(value)) => Ok(Self::Failed(Decode::read(value)?)),
                _ => Err(DecodeError::invalid("Invalid HelperError case")),
            }
        }
    }
    #[derive(Debug, PartialEq)]
    pub enum HelperEvent {
        Output(HelperOutput),
        StdoutActivity(DecimalU64),
        Terminal(HelperTerminal),
    }
    impl serde::Serialize for HelperEvent {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
            match self {
                Self::Output(value) => Tagged {
                    tag: "output",
                    value,
                }
                .serialize(serializer),
                Self::StdoutActivity(value) => Tagged {
                    tag: "stdout-activity",
                    value,
                }
                .serialize(serializer),
                Self::Terminal(value) => Tagged {
                    tag: "terminal",
                    value,
                }
                .serialize(serializer),
            }
        }
    }
    impl Decode for HelperEvent {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let case = Case::read(raw)?;
            match (case.tag.as_str(), case.value) {
                ("output", Some(value)) => Ok(Self::Output(Decode::read(value)?)),
                ("stdout-activity", Some(value)) => Ok(Self::StdoutActivity(Decode::read(value)?)),
                ("terminal", Some(value)) => Ok(Self::Terminal(Decode::read(value)?)),
                _ => Err(DecodeError::invalid("Invalid HelperEvent case")),
            }
        }
    }
    #[derive(Debug, PartialEq)]
    pub enum HelperPollState {
        Pending,
        Event(HelperEvent),
        End,
    }
    impl serde::Serialize for HelperPollState {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
            match self {
                Self::Pending => serializer.serialize_str("pending"),
                Self::Event(value) => Tagged {
                    tag: "event",
                    value,
                }
                .serialize(serializer),
                Self::End => serializer.serialize_str("end"),
            }
        }
    }
    impl Decode for HelperPollState {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let case = Case::read(raw)?;
            match (case.tag.as_str(), case.value) {
                ("pending", None) => Ok(Self::Pending),
                ("event", Some(value)) => Ok(Self::Event(Decode::read(value)?)),
                ("end", None) => Ok(Self::End),
                _ => Err(DecodeError::invalid("Invalid HelperPollState case")),
            }
        }
    }
    #[derive(Debug, PartialEq)]
    pub enum HelperTerminal {
        Exited(HelperExit),
        Cancelled,
        TimedOut,
        Failed(String),
    }
    impl serde::Serialize for HelperTerminal {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
            match self {
                Self::Exited(value) => Tagged {
                    tag: "exited",
                    value,
                }
                .serialize(serializer),
                Self::Cancelled => serializer.serialize_str("cancelled"),
                Self::TimedOut => serializer.serialize_str("timed-out"),
                Self::Failed(value) => Tagged {
                    tag: "failed",
                    value,
                }
                .serialize(serializer),
            }
        }
    }
    impl Decode for HelperTerminal {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let case = Case::read(raw)?;
            match (case.tag.as_str(), case.value) {
                ("exited", Some(value)) => Ok(Self::Exited(Decode::read(value)?)),
                ("cancelled", None) => Ok(Self::Cancelled),
                ("timed-out", None) => Ok(Self::TimedOut),
                ("failed", Some(value)) => Ok(Self::Failed(Decode::read(value)?)),
                _ => Err(DecodeError::invalid("Invalid HelperTerminal case")),
            }
        }
    }
    #[derive(Debug, PartialEq)]
    pub enum StagingError {
        Denied,
        Failed(String),
    }
    impl serde::Serialize for StagingError {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
            match self {
                Self::Denied => serializer.serialize_str("denied"),
                Self::Failed(value) => Tagged {
                    tag: "failed",
                    value,
                }
                .serialize(serializer),
            }
        }
    }
    impl Decode for StagingError {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let case = Case::read(raw)?;
            match (case.tag.as_str(), case.value) {
                ("denied", None) => Ok(Self::Denied),
                ("failed", Some(value)) => Ok(Self::Failed(Decode::read(value)?)),
                _ => Err(DecodeError::invalid("Invalid StagingError case")),
            }
        }
    }
    #[derive(Debug, PartialEq)]
    pub enum StreamError {
        Denied,
        Missing,
        Failed(String),
    }
    impl serde::Serialize for StreamError {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
            match self {
                Self::Denied => serializer.serialize_str("denied"),
                Self::Missing => serializer.serialize_str("missing"),
                Self::Failed(value) => Tagged {
                    tag: "failed",
                    value,
                }
                .serialize(serializer),
            }
        }
    }
    impl Decode for StreamError {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let case = Case::read(raw)?;
            match (case.tag.as_str(), case.value) {
                ("denied", None) => Ok(Self::Denied),
                ("missing", None) => Ok(Self::Missing),
                ("failed", Some(value)) => Ok(Self::Failed(Decode::read(value)?)),
                _ => Err(DecodeError::invalid("Invalid StreamError case")),
            }
        }
    }
    #[derive(Debug, PartialEq)]
    pub enum HelperOutputStream {
        Stdout,
        Stderr,
    }
    impl serde::Serialize for HelperOutputStream {
        fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
            match self {
                Self::Stdout => serializer.serialize_str("stdout"),
                Self::Stderr => serializer.serialize_str("stderr"),
            }
        }
    }
    impl Decode for HelperOutputStream {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let case = Case::read(raw)?;
            match (case.tag.as_str(), case.value) {
                ("stdout", None) => Ok(Self::Stdout),
                ("stderr", None) => Ok(Self::Stderr),
                _ => Err(DecodeError::invalid("Invalid HelperOutputStream case")),
            }
        }
    }
    #[derive(Debug, PartialEq)]
    pub enum ByteStreamResource {}
    impl Resource for ByteStreamResource {
        const KIND: super::ResourceKind = super::ResourceKind::IoHostByteStream;
    }
    pub type ByteStream = Handle<ByteStreamResource>;
    #[derive(Debug, PartialEq)]
    pub enum StagedWriterResource {}
    impl Resource for StagedWriterResource {
        const KIND: super::ResourceKind = super::ResourceKind::IoHostStagedWriter;
    }
    pub type StagedWriter = Handle<StagedWriterResource>;
    #[derive(Debug, PartialEq)]
    pub enum StagingAreaResource {}
    impl Resource for StagingAreaResource {
        const KIND: super::ResourceKind = super::ResourceKind::IoHostStagingArea;
    }
    pub type StagingArea = Handle<StagingAreaResource>;
    #[derive(Debug, PartialEq)]
    pub enum HelperProcessResource {}
    impl Resource for HelperProcessResource {
        const KIND: super::ResourceKind = super::ResourceKind::IoHostHelperProcess;
    }
    pub type HelperProcess = Handle<HelperProcessResource>;
    #[derive(Debug, PartialEq, serde::Serialize)]
    #[serde(rename_all = "kebab-case")]
    pub struct OpenStagedArtifactParams {
        pub artifact: StagedArtifact,
        pub offset: DecimalU64,
        pub length: Option<DecimalU64>,
    }
    impl Decode for OpenStagedArtifactParams {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let mut fields = Object::read(raw)?;
            let record = Self {
                artifact: fields.take("artifact")?,
                offset: fields.take("offset")?,
                length: fields.take("length")?,
            };
            fields.finish()?;
            Ok(record)
        }
    }
    pub type OpenStagedArtifactReply = Outcome<ByteStream, StreamError>;
    impl super::Call for OpenStagedArtifactParams {
        const METHOD: super::Method = super::Method::IoHostOpenStagedArtifact;
        type Reply = OpenStagedArtifactReply;
    }
    #[derive(Debug, PartialEq, serde::Serialize)]
    #[serde(rename_all = "kebab-case")]
    pub struct OpenStagingAreaParams {}
    impl Decode for OpenStagingAreaParams {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let fields = Object::read(raw)?;
            let record = Self {};
            fields.finish()?;
            Ok(record)
        }
    }
    pub type OpenStagingAreaReply = StagingArea;
    impl super::Call for OpenStagingAreaParams {
        const METHOD: super::Method = super::Method::IoHostOpenStagingArea;
        type Reply = OpenStagingAreaReply;
    }
    #[derive(Debug, PartialEq, serde::Serialize)]
    #[serde(rename_all = "kebab-case")]
    pub struct StartHelperParams {
        pub name: String,
        pub args: Vec<String>,
        pub input: Option<ByteStream>,
        pub output: Option<StagedWriter>,
        pub credentials: Vec<CredentialBinding>,
    }
    impl Decode for StartHelperParams {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let mut fields = Object::read(raw)?;
            let record = Self {
                name: fields.take("name")?,
                args: fields.take("args")?,
                input: fields.take("input")?,
                output: fields.take("output")?,
                credentials: fields.take("credentials")?,
            };
            fields.finish()?;
            Ok(record)
        }
    }
    pub type StartHelperReply = Outcome<HelperProcess, HelperError>;
    impl super::Call for StartHelperParams {
        const METHOD: super::Method = super::Method::IoHostStartHelper;
        type Reply = StartHelperReply;
    }
    #[derive(Debug, PartialEq, serde::Serialize)]
    #[serde(rename_all = "kebab-case")]
    pub struct ByteStreamReadParams {
        #[serde(rename = "self")]
        pub receiver: Borrowed<ByteStream>,
    }
    impl Decode for ByteStreamReadParams {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let mut fields = Object::read(raw)?;
            let record = Self {
                receiver: fields.take("self")?,
            };
            fields.finish()?;
            Ok(record)
        }
    }
    pub type ByteStreamReadReply = Outcome<Option<Vec<u8>>, StreamError>;
    impl super::Call for ByteStreamReadParams {
        const METHOD: super::Method = super::Method::IoHostByteStreamRead;
        type Reply = ByteStreamReadReply;
    }
    #[derive(Debug, PartialEq, serde::Serialize)]
    #[serde(rename_all = "kebab-case")]
    pub struct StagedWriterWriteParams {
        #[serde(rename = "self")]
        pub receiver: Borrowed<StagedWriter>,
        pub bytes: Vec<u8>,
    }
    impl Decode for StagedWriterWriteParams {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let mut fields = Object::read(raw)?;
            let record = Self {
                receiver: fields.take("self")?,
                bytes: fields.take("bytes")?,
            };
            fields.finish()?;
            Ok(record)
        }
    }
    pub type StagedWriterWriteReply = Outcome<(), StagingError>;
    impl super::Call for StagedWriterWriteParams {
        const METHOD: super::Method = super::Method::IoHostStagedWriterWrite;
        type Reply = StagedWriterWriteReply;
    }
    #[derive(Debug, PartialEq, serde::Serialize)]
    #[serde(rename_all = "kebab-case")]
    pub struct StagedWriterFinishParams {
        #[serde(rename = "self")]
        pub receiver: Borrowed<StagedWriter>,
    }
    impl Decode for StagedWriterFinishParams {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let mut fields = Object::read(raw)?;
            let record = Self {
                receiver: fields.take("self")?,
            };
            fields.finish()?;
            Ok(record)
        }
    }
    pub type StagedWriterFinishReply = Outcome<StagedArtifact, StagingError>;
    impl super::Call for StagedWriterFinishParams {
        const METHOD: super::Method = super::Method::IoHostStagedWriterFinish;
        type Reply = StagedWriterFinishReply;
    }
    #[derive(Debug, PartialEq, serde::Serialize)]
    #[serde(rename_all = "kebab-case")]
    pub struct StagingAreaCreateParams {
        #[serde(rename = "self")]
        pub receiver: Borrowed<StagingArea>,
        pub media_type: Option<String>,
        pub metadata: Vec<PluginMetadata>,
    }
    impl Decode for StagingAreaCreateParams {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let mut fields = Object::read(raw)?;
            let record = Self {
                receiver: fields.take("self")?,
                media_type: fields.take("media-type")?,
                metadata: fields.take("metadata")?,
            };
            fields.finish()?;
            Ok(record)
        }
    }
    pub type StagingAreaCreateReply = Outcome<StagedWriter, StagingError>;
    impl super::Call for StagingAreaCreateParams {
        const METHOD: super::Method = super::Method::IoHostStagingAreaCreate;
        type Reply = StagingAreaCreateReply;
    }
    #[derive(Debug, PartialEq, serde::Serialize)]
    #[serde(rename_all = "kebab-case")]
    pub struct HelperProcessNextEventParams {
        #[serde(rename = "self")]
        pub receiver: Borrowed<HelperProcess>,
        pub wait_ms: u32,
    }
    impl Decode for HelperProcessNextEventParams {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let mut fields = Object::read(raw)?;
            let record = Self {
                receiver: fields.take("self")?,
                wait_ms: fields.take("wait-ms")?,
            };
            fields.finish()?;
            Ok(record)
        }
    }
    pub type HelperProcessNextEventReply = HelperPollResult;
    impl super::Call for HelperProcessNextEventParams {
        const METHOD: super::Method = super::Method::IoHostHelperProcessNextEvent;
        type Reply = HelperProcessNextEventReply;
    }
    #[derive(Debug, PartialEq, serde::Serialize)]
    #[serde(rename_all = "kebab-case")]
    pub struct HelperProcessCancelParams {
        #[serde(rename = "self")]
        pub receiver: Borrowed<HelperProcess>,
    }
    impl Decode for HelperProcessCancelParams {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let mut fields = Object::read(raw)?;
            let record = Self {
                receiver: fields.take("self")?,
            };
            fields.finish()?;
            Ok(record)
        }
    }
    pub type HelperProcessCancelReply = ();
    impl super::Call for HelperProcessCancelParams {
        const METHOD: super::Method = super::Method::IoHostHelperProcessCancel;
        type Reply = HelperProcessCancelReply;
    }
}
pub mod logging_host {
    use crate::rpc::codegen::*;
    #[derive(Debug, PartialEq, serde::Serialize)]
    #[serde(rename_all = "kebab-case")]
    pub struct LogParams {
        pub message: String,
    }
    impl Decode for LogParams {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let mut fields = Object::read(raw)?;
            let record = Self {
                message: fields.take("message")?,
            };
            fields.finish()?;
            Ok(record)
        }
    }
    pub type LogReply = ();
    impl super::Call for LogParams {
        const METHOD: super::Method = super::Method::LoggingHostLog;
        type Reply = LogReply;
    }
}
pub mod plugin_types {
    use crate::rpc::codegen::*;
    #[derive(Debug, PartialEq, serde::Serialize)]
    #[serde(rename_all = "kebab-case")]
    pub struct PluginErrorDetail {
        pub message: String,
        pub retryable: bool,
    }
    impl Decode for PluginErrorDetail {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let mut fields = Object::read(raw)?;
            let record = Self {
                message: fields.take("message")?,
                retryable: fields.take("retryable")?,
            };
            fields.finish()?;
            Ok(record)
        }
    }
}
pub mod progress_host {
    use crate::rpc::codegen::*;
    #[derive(Debug, PartialEq, serde::Serialize)]
    #[serde(rename_all = "kebab-case")]
    pub struct Progress {
        pub stage: String,
        pub fraction: Option<FiniteF64>,
    }
    impl Decode for Progress {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let mut fields = Object::read(raw)?;
            let record = Self {
                stage: fields.take("stage")?,
                fraction: fields.take("fraction")?,
            };
            fields.finish()?;
            Ok(record)
        }
    }
    #[derive(Debug, PartialEq, serde::Serialize)]
    #[serde(rename_all = "kebab-case")]
    pub struct ReportProgressParams {
        pub progress: Progress,
    }
    impl Decode for ReportProgressParams {
        fn read(raw: &RawValue) -> Result<Self, DecodeError> {
            let mut fields = Object::read(raw)?;
            let record = Self {
                progress: fields.take("progress")?,
            };
            fields.finish()?;
            Ok(record)
        }
    }
    pub type ReportProgressReply = ();
    impl super::Call for ReportProgressParams {
        const METHOD: super::Method = super::Method::ProgressHostReportProgress;
        type Reply = ReportProgressReply;
    }
}
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Serialize)]
pub enum Method {
    #[serde(rename = "stashd:plugin/input-host.open-credential")]
    InputHostOpenCredential,
    #[serde(rename = "stashd:plugin/input-host.commit-discovery-batch")]
    InputHostCommitDiscoveryBatch,
    #[serde(rename = "stashd:plugin/input-host.acquisition-state")]
    InputHostAcquisitionState,
    #[serde(rename = "stashd:plugin/input-host.confirm-resume")]
    InputHostConfirmResume,
    #[serde(rename = "stashd:plugin/input-host.update-expectations")]
    InputHostUpdateExpectations,
    #[serde(rename = "stashd:plugin/input-host.reserve")]
    InputHostReserve,
    #[serde(rename = "stashd:plugin/input-host.credential-access.read")]
    InputHostCredentialAccessRead,
    #[serde(rename = "stashd:plugin/input-host.acquisition-reservation.extend")]
    InputHostAcquisitionReservationExtend,
    #[serde(rename = "stashd:plugin/input-host.acquisition-reservation.open-writer")]
    InputHostAcquisitionReservationOpenWriter,
    #[serde(rename = "stashd:plugin/input-host.acquisition-reservation.checkpoint")]
    InputHostAcquisitionReservationCheckpoint,
    #[serde(rename = "stashd:plugin/input-plugin.can-resolve")]
    InputPluginCanResolve,
    #[serde(rename = "stashd:plugin/input-plugin.resolve")]
    InputPluginResolve,
    #[serde(rename = "stashd:plugin/input-plugin.discover")]
    InputPluginDiscover,
    #[serde(rename = "stashd:plugin/input-plugin.acquire")]
    InputPluginAcquire,
    #[serde(rename = "stashd:plugin/broadcast-host.open-asset")]
    BroadcastHostOpenAsset,
    #[serde(rename = "stashd:plugin/broadcast-host.item-collection.next")]
    BroadcastHostItemCollectionNext,
    #[serde(rename = "stashd:plugin/broadcast-host.publication-reporter.report-files")]
    BroadcastHostPublicationReporterReportFiles,
    #[serde(
        rename = "stashd:plugin/broadcast-host.publication-reporter.report-destination-metadata"
    )]
    BroadcastHostPublicationReporterReportDestinationMetadata,
    #[serde(rename = "stashd:plugin/broadcast-plugin.publish")]
    BroadcastPluginPublish,
    #[serde(rename = "stashd:plugin/broadcast-plugin.operation")]
    BroadcastPluginOperation,
    #[serde(rename = "stashd:plugin/enrichment-host.open-asset")]
    EnrichmentHostOpenAsset,
    #[serde(rename = "stashd:plugin/enrichment-plugin.capabilities")]
    EnrichmentPluginCapabilities,
    #[serde(rename = "stashd:plugin/enrichment-plugin.enrich")]
    EnrichmentPluginEnrich,
    #[serde(rename = "stashd:plugin/collection-export-plugin.export-collection")]
    CollectionExportPluginExportCollection,
    #[serde(rename = "stashd:plugin/http-host.open-http-client")]
    HttpHostOpenHttpClient,
    #[serde(rename = "stashd:plugin/http-host.http-client.request")]
    HttpHostHttpClientRequest,
    #[serde(rename = "stashd:plugin/io-host.open-staged-artifact")]
    IoHostOpenStagedArtifact,
    #[serde(rename = "stashd:plugin/io-host.open-staging-area")]
    IoHostOpenStagingArea,
    #[serde(rename = "stashd:plugin/io-host.start-helper")]
    IoHostStartHelper,
    #[serde(rename = "stashd:plugin/io-host.byte-stream.read")]
    IoHostByteStreamRead,
    #[serde(rename = "stashd:plugin/io-host.staged-writer.write")]
    IoHostStagedWriterWrite,
    #[serde(rename = "stashd:plugin/io-host.staged-writer.finish")]
    IoHostStagedWriterFinish,
    #[serde(rename = "stashd:plugin/io-host.staging-area.create")]
    IoHostStagingAreaCreate,
    #[serde(rename = "stashd:plugin/io-host.helper-process.next-event")]
    IoHostHelperProcessNextEvent,
    #[serde(rename = "stashd:plugin/io-host.helper-process.cancel")]
    IoHostHelperProcessCancel,
    #[serde(rename = "stashd:plugin/logging-host.log")]
    LoggingHostLog,
    #[serde(rename = "stashd:plugin/progress-host.report-progress")]
    ProgressHostReportProgress,
}
impl Method {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::InputHostOpenCredential => "stashd:plugin/input-host.open-credential",
            Self::InputHostCommitDiscoveryBatch => {
                "stashd:plugin/input-host.commit-discovery-batch"
            }
            Self::InputHostAcquisitionState => "stashd:plugin/input-host.acquisition-state",
            Self::InputHostConfirmResume => "stashd:plugin/input-host.confirm-resume",
            Self::InputHostUpdateExpectations => "stashd:plugin/input-host.update-expectations",
            Self::InputHostReserve => "stashd:plugin/input-host.reserve",
            Self::InputHostCredentialAccessRead => {
                "stashd:plugin/input-host.credential-access.read"
            }
            Self::InputHostAcquisitionReservationExtend => {
                "stashd:plugin/input-host.acquisition-reservation.extend"
            }
            Self::InputHostAcquisitionReservationOpenWriter => {
                "stashd:plugin/input-host.acquisition-reservation.open-writer"
            }
            Self::InputHostAcquisitionReservationCheckpoint => {
                "stashd:plugin/input-host.acquisition-reservation.checkpoint"
            }
            Self::InputPluginCanResolve => "stashd:plugin/input-plugin.can-resolve",
            Self::InputPluginResolve => "stashd:plugin/input-plugin.resolve",
            Self::InputPluginDiscover => "stashd:plugin/input-plugin.discover",
            Self::InputPluginAcquire => "stashd:plugin/input-plugin.acquire",
            Self::BroadcastHostOpenAsset => "stashd:plugin/broadcast-host.open-asset",
            Self::BroadcastHostItemCollectionNext => {
                "stashd:plugin/broadcast-host.item-collection.next"
            }
            Self::BroadcastHostPublicationReporterReportFiles => {
                "stashd:plugin/broadcast-host.publication-reporter.report-files"
            }
            Self::BroadcastHostPublicationReporterReportDestinationMetadata => {
                "stashd:plugin/broadcast-host.publication-reporter.report-destination-metadata"
            }
            Self::BroadcastPluginPublish => "stashd:plugin/broadcast-plugin.publish",
            Self::BroadcastPluginOperation => "stashd:plugin/broadcast-plugin.operation",
            Self::EnrichmentHostOpenAsset => "stashd:plugin/enrichment-host.open-asset",
            Self::EnrichmentPluginCapabilities => "stashd:plugin/enrichment-plugin.capabilities",
            Self::EnrichmentPluginEnrich => "stashd:plugin/enrichment-plugin.enrich",
            Self::CollectionExportPluginExportCollection => {
                "stashd:plugin/collection-export-plugin.export-collection"
            }
            Self::HttpHostOpenHttpClient => "stashd:plugin/http-host.open-http-client",
            Self::HttpHostHttpClientRequest => "stashd:plugin/http-host.http-client.request",
            Self::IoHostOpenStagedArtifact => "stashd:plugin/io-host.open-staged-artifact",
            Self::IoHostOpenStagingArea => "stashd:plugin/io-host.open-staging-area",
            Self::IoHostStartHelper => "stashd:plugin/io-host.start-helper",
            Self::IoHostByteStreamRead => "stashd:plugin/io-host.byte-stream.read",
            Self::IoHostStagedWriterWrite => "stashd:plugin/io-host.staged-writer.write",
            Self::IoHostStagedWriterFinish => "stashd:plugin/io-host.staged-writer.finish",
            Self::IoHostStagingAreaCreate => "stashd:plugin/io-host.staging-area.create",
            Self::IoHostHelperProcessNextEvent => "stashd:plugin/io-host.helper-process.next-event",
            Self::IoHostHelperProcessCancel => "stashd:plugin/io-host.helper-process.cancel",
            Self::LoggingHostLog => "stashd:plugin/logging-host.log",
            Self::ProgressHostReportProgress => "stashd:plugin/progress-host.report-progress",
        }
    }
}
impl std::str::FromStr for Method {
    type Err = DecodeError;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "stashd:plugin/input-host.open-credential" => Ok(Self::InputHostOpenCredential),
            "stashd:plugin/input-host.commit-discovery-batch" => {
                Ok(Self::InputHostCommitDiscoveryBatch)
            }
            "stashd:plugin/input-host.acquisition-state" => Ok(Self::InputHostAcquisitionState),
            "stashd:plugin/input-host.confirm-resume" => Ok(Self::InputHostConfirmResume),
            "stashd:plugin/input-host.update-expectations" => Ok(Self::InputHostUpdateExpectations),
            "stashd:plugin/input-host.reserve" => Ok(Self::InputHostReserve),
            "stashd:plugin/input-host.credential-access.read" => {
                Ok(Self::InputHostCredentialAccessRead)
            }
            "stashd:plugin/input-host.acquisition-reservation.extend" => {
                Ok(Self::InputHostAcquisitionReservationExtend)
            }
            "stashd:plugin/input-host.acquisition-reservation.open-writer" => {
                Ok(Self::InputHostAcquisitionReservationOpenWriter)
            }
            "stashd:plugin/input-host.acquisition-reservation.checkpoint" => {
                Ok(Self::InputHostAcquisitionReservationCheckpoint)
            }
            "stashd:plugin/input-plugin.can-resolve" => Ok(Self::InputPluginCanResolve),
            "stashd:plugin/input-plugin.resolve" => Ok(Self::InputPluginResolve),
            "stashd:plugin/input-plugin.discover" => Ok(Self::InputPluginDiscover),
            "stashd:plugin/input-plugin.acquire" => Ok(Self::InputPluginAcquire),
            "stashd:plugin/broadcast-host.open-asset" => Ok(Self::BroadcastHostOpenAsset),
            "stashd:plugin/broadcast-host.item-collection.next" => {
                Ok(Self::BroadcastHostItemCollectionNext)
            }
            "stashd:plugin/broadcast-host.publication-reporter.report-files" => {
                Ok(Self::BroadcastHostPublicationReporterReportFiles)
            }
            "stashd:plugin/broadcast-host.publication-reporter.report-destination-metadata" => {
                Ok(Self::BroadcastHostPublicationReporterReportDestinationMetadata)
            }
            "stashd:plugin/broadcast-plugin.publish" => Ok(Self::BroadcastPluginPublish),
            "stashd:plugin/broadcast-plugin.operation" => Ok(Self::BroadcastPluginOperation),
            "stashd:plugin/enrichment-host.open-asset" => Ok(Self::EnrichmentHostOpenAsset),
            "stashd:plugin/enrichment-plugin.capabilities" => {
                Ok(Self::EnrichmentPluginCapabilities)
            }
            "stashd:plugin/enrichment-plugin.enrich" => Ok(Self::EnrichmentPluginEnrich),
            "stashd:plugin/collection-export-plugin.export-collection" => {
                Ok(Self::CollectionExportPluginExportCollection)
            }
            "stashd:plugin/http-host.open-http-client" => Ok(Self::HttpHostOpenHttpClient),
            "stashd:plugin/http-host.http-client.request" => Ok(Self::HttpHostHttpClientRequest),
            "stashd:plugin/io-host.open-staged-artifact" => Ok(Self::IoHostOpenStagedArtifact),
            "stashd:plugin/io-host.open-staging-area" => Ok(Self::IoHostOpenStagingArea),
            "stashd:plugin/io-host.start-helper" => Ok(Self::IoHostStartHelper),
            "stashd:plugin/io-host.byte-stream.read" => Ok(Self::IoHostByteStreamRead),
            "stashd:plugin/io-host.staged-writer.write" => Ok(Self::IoHostStagedWriterWrite),
            "stashd:plugin/io-host.staged-writer.finish" => Ok(Self::IoHostStagedWriterFinish),
            "stashd:plugin/io-host.staging-area.create" => Ok(Self::IoHostStagingAreaCreate),
            "stashd:plugin/io-host.helper-process.next-event" => {
                Ok(Self::IoHostHelperProcessNextEvent)
            }
            "stashd:plugin/io-host.helper-process.cancel" => Ok(Self::IoHostHelperProcessCancel),
            "stashd:plugin/logging-host.log" => Ok(Self::LoggingHostLog),
            "stashd:plugin/progress-host.report-progress" => Ok(Self::ProgressHostReportProgress),
            _ => Err(DecodeError::invalid("Unknown Method")),
        }
    }
}
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Serialize)]
pub enum ResourceKind {
    #[serde(rename = "stashd:plugin/input-host.credential-access")]
    InputHostCredentialAccess,
    #[serde(rename = "stashd:plugin/input-host.acquisition-reservation")]
    InputHostAcquisitionReservation,
    #[serde(rename = "stashd:plugin/broadcast-host.item-collection")]
    BroadcastHostItemCollection,
    #[serde(rename = "stashd:plugin/broadcast-host.publication-reporter")]
    BroadcastHostPublicationReporter,
    #[serde(rename = "stashd:plugin/http-host.http-client")]
    HttpHostHttpClient,
    #[serde(rename = "stashd:plugin/io-host.byte-stream")]
    IoHostByteStream,
    #[serde(rename = "stashd:plugin/io-host.staged-writer")]
    IoHostStagedWriter,
    #[serde(rename = "stashd:plugin/io-host.staging-area")]
    IoHostStagingArea,
    #[serde(rename = "stashd:plugin/io-host.helper-process")]
    IoHostHelperProcess,
}
impl ResourceKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::InputHostCredentialAccess => "stashd:plugin/input-host.credential-access",
            Self::InputHostAcquisitionReservation => {
                "stashd:plugin/input-host.acquisition-reservation"
            }
            Self::BroadcastHostItemCollection => "stashd:plugin/broadcast-host.item-collection",
            Self::BroadcastHostPublicationReporter => {
                "stashd:plugin/broadcast-host.publication-reporter"
            }
            Self::HttpHostHttpClient => "stashd:plugin/http-host.http-client",
            Self::IoHostByteStream => "stashd:plugin/io-host.byte-stream",
            Self::IoHostStagedWriter => "stashd:plugin/io-host.staged-writer",
            Self::IoHostStagingArea => "stashd:plugin/io-host.staging-area",
            Self::IoHostHelperProcess => "stashd:plugin/io-host.helper-process",
        }
    }
}
impl std::str::FromStr for ResourceKind {
    type Err = DecodeError;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "stashd:plugin/input-host.credential-access" => Ok(Self::InputHostCredentialAccess),
            "stashd:plugin/input-host.acquisition-reservation" => {
                Ok(Self::InputHostAcquisitionReservation)
            }
            "stashd:plugin/broadcast-host.item-collection" => Ok(Self::BroadcastHostItemCollection),
            "stashd:plugin/broadcast-host.publication-reporter" => {
                Ok(Self::BroadcastHostPublicationReporter)
            }
            "stashd:plugin/http-host.http-client" => Ok(Self::HttpHostHttpClient),
            "stashd:plugin/io-host.byte-stream" => Ok(Self::IoHostByteStream),
            "stashd:plugin/io-host.staged-writer" => Ok(Self::IoHostStagedWriter),
            "stashd:plugin/io-host.staging-area" => Ok(Self::IoHostStagingArea),
            "stashd:plugin/io-host.helper-process" => Ok(Self::IoHostHelperProcess),
            _ => Err(DecodeError::invalid("Unknown ResourceKind")),
        }
    }
}
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Serialize)]
pub enum World {
    #[serde(rename = "input-world")]
    Input,
    #[serde(rename = "broadcast-world")]
    Broadcast,
    #[serde(rename = "enrichment-world")]
    Enrichment,
    #[serde(rename = "collection-export-world")]
    CollectionExport,
}
impl World {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Input => "input-world",
            Self::Broadcast => "broadcast-world",
            Self::Enrichment => "enrichment-world",
            Self::CollectionExport => "collection-export-world",
        }
    }
}
impl std::str::FromStr for World {
    type Err = DecodeError;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "input-world" => Ok(Self::Input),
            "broadcast-world" => Ok(Self::Broadcast),
            "enrichment-world" => Ok(Self::Enrichment),
            "collection-export-world" => Ok(Self::CollectionExport),
            _ => Err(DecodeError::invalid("Unknown World")),
        }
    }
}
pub mod input_world {
    pub use super::http_host;
    pub use super::input_host;
    pub use super::input_plugin;
    pub use super::io_host;
    pub use super::logging_host;
    pub use super::plugin_types;
    pub use super::progress_host;
}
pub mod broadcast_world {
    pub use super::broadcast_host;
    pub use super::broadcast_plugin;
    pub use super::http_host;
    pub use super::io_host;
    pub use super::logging_host;
    pub use super::plugin_types;
    pub use super::progress_host;
}
pub mod enrichment_world {
    pub use super::enrichment_host;
    pub use super::enrichment_plugin;
    pub use super::http_host;
    pub use super::io_host;
    pub use super::logging_host;
    pub use super::plugin_types;
    pub use super::progress_host;
}
pub mod collection_export_world {
    pub use super::collection_export_plugin;
    pub use super::logging_host;
    pub use super::plugin_types;
}

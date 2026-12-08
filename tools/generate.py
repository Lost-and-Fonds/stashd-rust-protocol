#!/usr/bin/env python3
"""Generate Rust wire declarations using the pinned Plugin API normaliser."""

import argparse
import json
from pathlib import Path
import re
import subprocess
import tempfile


API_REVISION = "b33c7d9cc9ec0c7cd609aff2900c3652f379d323"
WASM_TOOLS_VERSION = "wasm-tools 1.225.0"
ROOT = Path(__file__).resolve().parents[1]


def command(*args):
    return subprocess.check_output(args, text=True).strip()


def identifier(name):
    return name.replace("-", "_")


def pascal(name):
    return "".join(word.capitalize() for word in name.split("-"))


def literal(value):
    return json.dumps(value)


def rust_type(typ):
    if typ is None:
        return "()"
    match typ["kind"]:
        case "scalar":
            return {
                "bool": "bool", "string": "String",
                "u8": "u8", "u16": "u16", "u32": "u32", "u64": "DecimalU64",
                "s8": "i8", "s16": "i16", "s32": "i32", "s64": "DecimalI64",
                "f64": "FiniteF64",
            }[typ["name"]]
        case "named":
            return pascal(typ["name"])
        case "list":
            return f"Vec<{rust_type(typ['value'])}>"
        case "option":
            return f"Option<{rust_type(typ['value'])}>"
        case "result":
            return f"Outcome<{rust_type(typ['ok'])}, {rust_type(typ['error'])}>"
        case "borrow":
            return f"Borrowed<{rust_type(typ['value'])}>"
        case _:
            raise ValueError(f"Unsupported WIT type: {typ}")


def record(name, fields):
    lines = [
        "#[derive(Debug, PartialEq, serde::Serialize)]",
        '#[serde(rename_all = "kebab-case")]',
        f"pub struct {name} {{",
    ]
    for field in fields:
        key = field["name"]
        if key == "self":
            lines.append('#[serde(rename = "self")]')
        member = "receiver" if key == "self" else identifier(key)
        lines.append(f"pub {member}: {rust_type(field['type'])},")
    binding = "mut fields" if fields else "fields"
    lines += [
        "}",
        f"impl Decode for {name} {{",
        "fn read(raw: &RawValue) -> Result<Self, DecodeError> {",
        f"let {binding} = Object::read(raw)?;",
        "let record = Self {",
    ]
    for field in fields:
        key = field["name"]
        member = "receiver" if key == "self" else identifier(key)
        lines.append(f"{member}: fields.take({literal(key)})?,")
    lines += ["};", "fields.finish()?;", "Ok(record)", "}", "}"]
    return lines


def variant(name, cases):
    lines = ["#[derive(Debug, PartialEq)]", f"pub enum {name} {{"]
    for case in cases:
        typ = case["type"]
        payload = "" if typ is None else f"({rust_type(typ)})"
        lines.append(f"{pascal(case['name'])}{payload},")
    lines += [
        "}",
        f"impl serde::Serialize for {name} {{",
        "fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {",
        "match self {",
    ]
    for case in cases:
        tag = literal(case["name"])
        arm = f"Self::{pascal(case['name'])}"
        if case["type"] is None:
            lines.append(f"{arm} => serializer.serialize_str({tag}),")
        else:
            lines.append(f"{arm}(value) => Tagged {{ tag: {tag}, value }}.serialize(serializer),")
    lines += [
        "}", "}", "}",
        f"impl Decode for {name} {{",
        "fn read(raw: &RawValue) -> Result<Self, DecodeError> {",
        "let case = Case::read(raw)?;",
        "match (case.tag.as_str(), case.value) {",
    ]
    for case in cases:
        tag = literal(case["name"])
        arm = f"Self::{pascal(case['name'])}"
        if case["type"] is None:
            lines.append(f"({tag}, None) => Ok({arm}),")
        else:
            lines.append(f"({tag}, Some(value)) => Ok({arm}(Decode::read(value)?)),")
    lines += [f"_ => Err(DecodeError::invalid({literal(f'Invalid {name} case')})),", "}", "}", "}"]
    return lines


def identity(name, items):
    lines = [
        "#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde::Serialize)]",
        f"pub enum {name} {{",
    ]
    for case, value in items:
        lines += [f"#[serde(rename = {literal(value)})]", f"{case},"]
    lines += [
        "}",
        f"impl {name} {{",
        "pub const fn as_str(self) -> &'static str {",
        "match self {",
    ]
    lines.extend(f"Self::{case} => {literal(value)}," for case, value in items)
    lines += [
        "}", "}", "}",
        f"impl std::str::FromStr for {name} {{",
        "type Err = DecodeError;",
        "fn from_str(value: &str) -> Result<Self, Self::Err> {",
        "match value {",
    ]
    lines.extend(f"{literal(value)} => Ok(Self::{case})," for case, value in items)
    lines += [f"_ => Err(DecodeError::invalid({literal(f'Unknown {name}')})),", "}", "}", "}"]
    return lines


def generate(schema):
    if schema["schema_version"] != 1:
        raise ValueError("Unsupported WIT schema format")
    contract = schema["package"]
    prefix = contract.split("@")[0]
    interfaces = {}
    worlds = {}
    for source in schema["contracts"]:
        interfaces.update(source["interfaces"])
        worlds.update(source["worlds"])
    lines = [
        f"// Generated from Plugin API {API_REVISION}. Do not edit.",
        "// Upstream WIT: Copyright (c) 2026 Hazel Fidecaro (MIT; see LICENSE).",
        "use crate::rpc::{Call, DecodeError};",
        f"pub const CONTRACT: &str = {literal(contract)};",
    ]
    methods = []
    resources = []
    for name, interface in interfaces.items():
        module = []
        for typ, definition in interface["records"].items():
            module.extend(record(pascal(typ), definition["fields"]))
        for typ, definition in interface["variants"].items():
            module.extend(variant(pascal(typ), definition["values"]))
        for typ, definition in interface["enums"].items():
            cases = [{"name": case, "type": None} for case in definition["values"]]
            module.extend(variant(pascal(typ), cases))
        calls = [(None, call) for call in interface["functions"]]
        for resource in interface["resources"]:
            key = resource["name"]
            typ = pascal(key)
            marker = f"{typ}Resource"
            case = pascal(name) + typ
            resources.append((case, f"{prefix}/{name}.{key}"))
            module += [
                "#[derive(Debug, PartialEq)]",
                f"pub enum {marker} {{}}",
                f"impl Resource for {marker} {{",
                f"const KIND: super::ResourceKind = super::ResourceKind::{case};",
                "}",
                f"pub type {typ} = Handle<{marker}>;",
            ]
            calls.extend((key, call) for call in resource["functions"])
        for resource, call in calls:
            path = ".".join(filter(None, (resource, call["name"])))
            typ = "".join(pascal(part) for part in path.split("."))
            case = pascal(name) + typ
            methods.append((case, f"{prefix}/{name}.{path}"))
            fields = call["arguments"]
            if resource is not None:
                fields = [{
                    "name": "self",
                    "type": {"kind": "borrow", "value": {"kind": "named", "name": resource}},
                }, *fields]
            module.extend(record(f"{typ}Params", fields))
            module += [
                f"pub type {typ}Reply = {rust_type(call['result'])};",
                f"impl super::Call for {typ}Params {{",
                f"const METHOD: super::Method = super::Method::{case};",
                f"type Reply = {typ}Reply;",
                "}",
            ]
        lines += [f"pub mod {identifier(name)} {{", "use crate::rpc::codegen::*;"]
        emitted_types = set(re.findall(r"\b[A-Z]\w*\b", " ".join(module)))
        for typ, owner in interface["uses"].items():
            if pascal(typ) in emitted_types:
                lines.append(f"use super::{identifier(owner)}::{pascal(typ)};")
        lines += [*module, "}"]
    lines.extend(identity("Method", methods))
    lines.extend(identity("ResourceKind", resources))
    lines.extend(identity("World", [(pascal(name.removesuffix("-world")), name) for name in worlds]))
    for name, world in worlds.items():
        lines.append(f"pub mod {identifier(name)} {{")
        for interface in dict.fromkeys(world["imports"] + world["exports"]):
            lines.append(f"pub use super::{identifier(interface)};")
        lines.append("}")
    return "\n".join(lines) + "\n"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--api", type=Path, required=True)
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    api = args.api.resolve()
    if command("git", "-C", api, "rev-parse", "HEAD") != API_REVISION:
        parser.error(f"Plugin API checkout must be at {API_REVISION}")
    if command("git", "-C", api, "status", "--porcelain", "--", "wit", "schema", "tools", "protocol"):
        parser.error("Plugin API inputs must be clean")
    if command("wasm-tools", "--version").split()[:2] != WASM_TOOLS_VERSION.split():
        parser.error(f"Expected {WASM_TOOLS_VERSION}")
    with tempfile.TemporaryDirectory() as directory:
        output = Path(directory)
        subprocess.run([
            "python3", api / "tools/extract_wit.py", "--repo-root", api, "--output-dir", output,
        ], check=True)
        for schema in sorted(output.iterdir()):
            if schema.read_bytes() != (api / "schema" / schema.name).read_bytes():
                parser.error(f"Regenerated {schema.name} differs from the release")
        rust = output / "generated.rs"
        rust.write_text(generate(json.loads((output / "wit-schema.json").read_bytes())))
        subprocess.run(["rustfmt", "--edition", "2024", rust], check=True)
        artifacts = {ROOT / "src/generated.rs": rust}
        for vectors in ("rpc-v1-vectors.json", "input-acquisition-vectors.json"):
            artifacts[ROOT / "tests/vectors" / vectors] = api / "protocol" / vectors
        for destination, source in artifacts.items():
            expected = source.read_bytes()
            if args.check:
                if not destination.is_file() or destination.read_bytes() != expected:
                    parser.error(f"Generated artifact differs: {destination.relative_to(ROOT)}")
            else:
                destination.parent.mkdir(parents=True, exist_ok=True)
                destination.write_bytes(expected)


if __name__ == "__main__":
    main()

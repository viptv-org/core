#[path = "../wire.rs"]
mod wire;
use std::collections::BTreeMap;

use crux_core::type_generation::facet::TypeRegistry;
use facet_generate::Registry;
use facet_generate::reflection::format::{
    ContainerFormat as C, Format as F, Named, VariantFormat as V,
};
use serde::{Serialize, de::DeserializeOwned};
use serde_json::Value;
use viptv_engine::playback::{HistoryEntry, PlaybackRecord};
use viptv_engine::stremio::{SourceCandidate, SubtitleSnapshot};
use viptv_engine::{capabilities::*, identity::*, presentation::*, profile::*, query::*};

type RoundTrip = fn(Value) -> Option<Value>;
type Defaults = BTreeMap<(String, String), String>;

fn round_trip<T: Serialize + DeserializeOwned>(value: Value) -> Option<Value> {
    serde_json::to_value(serde_json::from_value::<T>(value).ok()?).ok()
}

macro_rules! contracts {
    ($($t:ty),* $(,)?) => {{
        let mut builder = TypeRegistry::new();
        $(builder.register_type::<$t>()?;)*
        let roots: Vec<(String, RoundTrip)> = vec![$((
            stringify!($t).rsplit(':').next().unwrap().trim().to_owned(),
            round_trip::<$t> as RoundTrip,
        )),*];
        (builder.build()?.registry(), roots)
    }};
}

fn ty(f: &F) -> String {
    match f {
        F::Str | F::Char => "String".into(),
        F::Bool => "Boolean".into(),
        F::TypeName(n) => n.name.clone(),
        F::Option(v) => format!("{}?", ty(v)),
        F::Seq(v) => format!("List<{}>", ty(v)),
        F::F32 | F::F64 => "Double".into(),
        F::U64 | F::I64 | F::U32 => "Long".into(),
        F::U8 | F::U16 | F::I8 | F::I16 | F::I32 => "Int".into(),
        other => panic!("Unsupported engine field: {other:?}"),
    }
}

struct Sampled<'r> {
    pointer: String,
    name: String,
    fields: &'r [Named<F>],
}

fn sample<'r>(
    registry: &'r Registry,
    format: &F,
    pointer: &str,
    stack: &mut Vec<String>,
    structs: &mut Vec<Sampled<'r>>,
) -> Value {
    match format {
        F::Str | F::Char => "x".into(),
        F::Bool => false.into(),
        F::Option(v) => sample(registry, v, pointer, stack, structs),
        F::Seq(v) => Value::Array(vec![sample(
            registry,
            v,
            &format!("{pointer}/0"),
            stack,
            structs,
        )]),
        F::F32 | F::F64 => 0.0.into(),
        F::U8 | F::U16 | F::U32 | F::U64 | F::I8 | F::I16 | F::I32 | F::I64 => 0.into(),
        F::TypeName(n) => match &registry[n] {
            C::Struct(fields, _) => {
                assert!(
                    !stack.contains(&n.name),
                    "Recursive engine contract: {}",
                    n.name
                );
                stack.push(n.name.clone());
                structs.push(Sampled {
                    pointer: pointer.to_owned(),
                    name: n.name.clone(),
                    fields,
                });
                let object = fields
                    .iter()
                    .map(|f| {
                        let at = format!("{pointer}/{}", f.name);
                        (
                            f.name.clone(),
                            sample(registry, &f.value, &at, stack, structs),
                        )
                    })
                    .collect();
                stack.pop();
                Value::Object(object)
            }
            C::Enum(variants, _, _) => variants.values().next().unwrap().name.clone().into(),
            other => panic!("Unsupported engine contract {}: {other:?}", n.name),
        },
        other => panic!("Unsupported engine field: {other:?}"),
    }
}

fn kotlin_default(owner: &str, field: &Named<F>, value: Option<&Value>) -> String {
    match (value, &field.value) {
        (None | Some(Value::Null), F::Option(_)) => "null".into(),
        (None, F::Seq(_)) => "emptyList()".into(),
        (None, F::Bool) => "false".into(),
        (Some(Value::Array(items)), F::Seq(_)) if items.is_empty() => "emptyList()".into(),
        (Some(Value::Bool(b)), F::Bool) => b.to_string(),
        (Some(Value::Number(n)), F::F32 | F::F64) => format!("{:?}", n.as_f64().unwrap()),
        (Some(Value::Number(n)), _) => n.to_string(),
        (Some(Value::String(s)), F::Str | F::Char) => {
            serde_json::to_string(s).unwrap().replace('$', "\\$")
        }
        (Some(Value::String(s)), F::TypeName(n)) => format!("{}.{}", n.name, s.to_uppercase()),
        (value, _) => panic!(
            "{owner}.{} defaults to {value:?}, which has no Kotlin literal",
            field.name
        ),
    }
}

fn defaults(registry: &Registry, roots: &[(String, RoundTrip)]) -> Defaults {
    let mut out = Defaults::new();
    for (root, round_trip) in roots {
        let name = registry.keys().find(|n| &n.name == root).expect(root);
        let mut structs = Vec::new();
        let full = sample(
            registry,
            &F::TypeName(name.clone()),
            "",
            &mut Vec::new(),
            &mut structs,
        );
        assert!(
            round_trip(full.clone()).is_some(),
            "{root} rejects its sample {full}"
        );
        for s in structs {
            for field in s.fields {
                let mut value = full.clone();
                value
                    .pointer_mut(&s.pointer)
                    .and_then(Value::as_object_mut)
                    .unwrap()
                    .remove(&field.name);
                if let Some(back) = round_trip(value) {
                    let restored = back.pointer(&s.pointer).and_then(|o| o.get(&field.name));
                    out.insert(
                        (s.name.clone(), field.name.clone()),
                        kotlin_default(&s.name, field, restored),
                    );
                }
            }
        }
    }
    out
}

fn kotlin(registry: &Registry, roots: &[(String, RoundTrip)]) -> String {
    let defaults = defaults(registry, roots);
    let mut kotlin = String::from(
        "// Generated from the Rust engine contracts.\npackage org.viptv.engine.wire\n\nimport kotlinx.serialization.Serializable\nimport kotlinx.serialization.SerialName\n\n",
    );
    for (name, container) in registry {
        match container {
            C::Struct(fields, _) => {
                kotlin.push_str(&format!("@Serializable\ndata class {}(\n", name.name));
                for f in fields {
                    let default = defaults
                        .get(&(name.name.clone(), f.name.clone()))
                        .map(|d| format!(" = {d}"))
                        .unwrap_or_default();
                    kotlin.push_str(&format!(
                        "    val {}: {}{},\n",
                        f.name,
                        ty(&f.value),
                        default
                    ));
                }
                kotlin.push_str(")\n\n");
            }
            C::Enum(variants, _, _) => {
                assert!(variants.values().all(|v| matches!(v.value, V::Unit)));
                kotlin.push_str(&format!("@Serializable\nenum class {} {{\n", name.name));
                for v in variants.values() {
                    kotlin.push_str(&format!(
                        "    @SerialName({:?}) {},\n",
                        v.name,
                        v.name.to_uppercase()
                    ));
                }
                kotlin.push_str("}\n\n");
            }
            other => panic!("Unsupported engine contract {}: {other:?}", name.name),
        }
    }
    kotlin
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let (registry, roots) = contracts![
        PluginDescriptor,
        CapabilityState,
        ProfileConfiguration,
        IntegrationConnection,
        HomeSnapshot,
        viptv_engine::live::LivePage,
        viptv_engine::live::LiveGuide,
        viptv_engine::live::LiveQuery,
        DetailSnapshot,
        CatalogPage,
        viptv_engine::library::LibrarySnapshot,
        viptv_engine::library::LibraryImportStatus,
        viptv_engine::library::LibraryMembershipSnapshot,
        SourceCandidate,
        viptv_engine::continuation::ContinuationPage,
        viptv_engine::continuation::NextEpisodeRequest,
        viptv_engine::continuation::NextEpisodeResult,
        viptv_engine::continuation::QueueVisibilityRequest,
        viptv_engine::continuation::QueueVisibilityReceipt,
        SubtitleSnapshot,
        PlaybackRecord,
        HistoryEntry,
        QueryControl,
        QueryValue,
        MappingEvidence,
    ];
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../generated/engine");
    std::fs::create_dir_all(&root)?;
    std::fs::write(root.join("wire.ts"), wire::generate(&registry))?;
    std::fs::write(root.join("EngineWire.kt"), kotlin(&registry, &roots))?;
    println!("Generated engine Kotlin and TypeScript contracts");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use facet::Facet;
    use serde::Deserialize;

    #[derive(Serialize, Deserialize, Facet)]
    #[repr(C)]
    enum Mode {
        Fast,
        Slow,
    }

    impl Default for Mode {
        fn default() -> Self {
            Mode::Slow
        }
    }

    #[derive(Serialize, Deserialize, Facet)]
    struct Inner {
        required: String,
        #[serde(default)]
        tags: Vec<String>,
    }

    #[derive(Serialize, Deserialize, Facet)]
    struct Outer {
        id: String,
        names: Vec<String>,
        flag: bool,
        note: Option<String>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        codecs: Vec<String>,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        ten_bit: bool,
        #[serde(default)]
        count: u32,
        #[serde(default)]
        mode: Mode,
        inner: Option<Inner>,
        items: Vec<Inner>,
    }

    fn generated() -> String {
        let (registry, roots) =
            (|| -> Result<_, Box<dyn std::error::Error>> { Ok(contracts![Outer]) })().unwrap();
        kotlin(&registry, &roots)
    }

    #[test]
    fn absent_tolerant_rust_fields_get_kotlin_defaults() {
        let out = generated();
        for line in [
            "val id: String,",
            "val names: List<String>,",
            "val flag: Boolean,",
            "val note: String? = null,",
            "val codecs: List<String> = emptyList(),",
            "val ten_bit: Boolean = false,",
            "val count: Long = 0,",
            "val mode: Mode = Mode.SLOW,",
            "val inner: Inner? = null,",
            "val items: List<Inner>,",
            "val required: String,",
            "val tags: List<String> = emptyList(),",
        ] {
            assert!(
                out.contains(&format!("    {line}\n")),
                "missing `{line}` in\n{out}"
            );
        }
    }

    #[test]
    fn source_candidate_release_facts_default() {
        let out = std::fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../generated/engine/EngineWire.kt"),
        )
        .unwrap();
        let (registry, roots) =
            (|| -> Result<_, Box<dyn std::error::Error>> { Ok(contracts![SourceCandidate]) })()
                .unwrap();
        let fresh = kotlin(&registry, &roots);
        for line in [
            "val audio_codecs: List<String> = emptyList(),",
            "val video_ten_bit: Boolean = false,",
        ] {
            assert!(fresh.contains(line), "{line}");
            assert!(
                out.contains(line),
                "generated/engine/EngineWire.kt is stale: {line}"
            );
        }
    }
}

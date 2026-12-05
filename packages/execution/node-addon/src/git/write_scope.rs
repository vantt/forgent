//! Mechanical JSON binding of the foundation leaf; no second matcher.
use crate::marshal::guarded_as;
use crate::{check, error};
use napi::Result;
use napi_derive::napi;
use serde_json::{json, Value};
/// The contract version `versions()` reports for this namespace: 1 is the first with `overlaps` and `collidingPairs`,
/// 2 the first with `globsMeet`, 3 the first with `matchesIncludingStore`.
pub const CONTRACT_VERSION: u32 = 3;

#[allow(dead_code)] // exported through N-API
#[napi]
pub fn write_scope(method: String, args: Value) -> Result<Value> {
    check()?;
    // A panic is the named `write-scope-internal-error`; every ordinary refusal keeps its own message.
    guarded_as("write-scope-internal-error", || {
        Ok(dispatch(&method, &args))
    })?
}

fn dispatch(method: &str, args: &Value) -> Result<Value> {
    let strings =
        |key: &str| serde_json::from_value::<Vec<String>>(args[key].clone()).map_err(error);
    match method {
        "canonicalize" => Ok(json!(fgos_write_scope::canonicalize(
            args["raw"]
                .as_str()
                .ok_or_else(|| error("write entry must be a string"))?
        )
        .map_err(error)?)),
        "canonicalizeAll" => Ok(json!(fgos_write_scope::canonicalize_all(&strings(
            "scope"
        )?)
        .map_err(error)?)),
        "matches" => Ok(json!(fgos_write_scope::matches(
            args["path"]
                .as_str()
                .ok_or_else(|| error("invalid query path"))?
                .as_bytes(),
            &strings("scope")?
        )
        .map_err(error)?)),
        "matchesIncludingStore" => Ok(json!(fgos_write_scope::matches_including_store(
            args["path"]
                .as_str()
                .ok_or_else(|| error("invalid query path"))?
                .as_bytes(),
            &strings("scope")?
        )
        .map_err(error)?)),
        "expand" => {
            let mappings = args["mappings"]
                .as_array()
                .ok_or_else(|| error("invalid mappings"))?
                .iter()
                .map(|m| {
                    Ok((
                        m["from"]
                            .as_str()
                            .ok_or_else(|| error("invalid mapping source"))?
                            .to_owned(),
                        serde_json::from_value(m["also"].clone()).map_err(error)?,
                    ))
                })
                .collect::<Result<Vec<_>>>()?;
            Ok(json!(fgos_write_scope::expand(
                &strings("scope")?,
                &mappings
            )
            .map_err(error)?))
        }
        "globsMeet" => Ok(json!(fgos_write_scope::globs_meet(
            &strings("a")?,
            &strings("b")?
        ))),
        "overlaps" => Ok(json!(fgos_write_scope::scopes_overlap(
            &strings("a")?,
            &strings("b")?
        )
        .map_err(error)?)),
        "collidingPairs" => {
            let items = args["items"]
                .as_array()
                .ok_or_else(|| error("invalid items"))?
                .iter()
                .map(|i| {
                    Ok(fgos_write_scope::Item {
                        id: i["id"]
                            .as_str()
                            .ok_or_else(|| error("invalid item id"))?
                            .to_owned(),
                        // A missing footprint is an item with no entries (`scope-empty`), never a refusal of the set.
                        scopes: if i["scopes"].is_null() {
                            Vec::new()
                        } else {
                            serde_json::from_value(i["scopes"].clone()).map_err(error)?
                        },
                    })
                })
                .collect::<Result<Vec<_>>>()?;
            let found = fgos_write_scope::colliding_pairs(&items);
            Ok(json!({
                "pairs": found.pairs.iter().map(|p| json!({"a": p.a, "b": p.b, "shared": p.shared})).collect::<Vec<_>>(),
                "problems": found.problems.iter().map(|p| {
                    let mut v = json!({"item": p.item, "code": p.code});
                    if let Some(e) = &p.entry { v["entry"] = json!(e); }
                    if let Some(w) = &p.why { v["why"] = json!(w); }
                    v
                }).collect::<Vec<_>>(),
                "truncated": found.truncated.as_ref().map(|t| json!({"reason": t.reason, "limit": t.limit})),
            }))
        }
        _ => Err(error("unknown-write-scope-method")),
    }
}

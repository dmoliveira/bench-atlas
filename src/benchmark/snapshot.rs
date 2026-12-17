//! Check a new local run against the reviewed output embedded at build time.
use super::Scores;
use anyhow::{Context, Result, ensure};
use serde_json::Value;

/// Check all split hashes, models, counts and diagnostics. The platform and
/// software version may differ. Return the largest absolute metric difference.
pub fn check_snapshot(scores: &Scores) -> Result<f64> {
    check(&scores.id, scores)
}

pub(super) fn check(id: &str, scores: &impl serde::Serialize) -> Result<f64> {
    let frozen: Vec<Value> = serde_json::from_str(include_str!("../../docs/rust-results.json"))?;
    let expected = frozen
        .iter()
        .find(|s| s["id"] == id)
        .with_context(|| format!("missing benchmark snapshot for {id}"))?;
    let mut actual = serde_json::to_value(scores)?;
    for field in ["platform", "version"] {
        actual[field] = expected[field].clone();
    }
    compare(&actual, expected, id)
}

// The comparison includes every field, including optional group hashes and
// nested confusion matrices. Tolerance applies to float-valued metrics only.
fn compare(actual: &Value, expected: &Value, path: &str) -> Result<f64> {
    let mut delta: f64 = 0.;
    match (actual, expected) {
        (Value::Object(a), Value::Object(b)) => {
            ensure!(a.keys().eq(b.keys()), "snapshot fields differ at {path}");
            for (key, val) in a {
                delta = delta.max(compare(val, &b[key], &format!("{path}.{key}"))?);
            }
        }
        (Value::Array(a), Value::Array(b)) => {
            ensure!(a.len() == b.len(), "snapshot length differs at {path}");
            for (i, (x, y)) in a.iter().zip(b).enumerate() {
                delta = delta.max(compare(x, y, &format!("{path}[{i}]"))?);
            }
        }
        (Value::Number(a), Value::Number(b)) if a.is_f64() && b.is_f64() => {
            delta = (a.as_f64().unwrap() - b.as_f64().unwrap()).abs();
            ensure!(
                delta <= 1e-12,
                "snapshot mismatch at {path}: {actual} vs {expected}"
            );
        }
        _ => ensure!(
            actual == expected,
            "snapshot mismatch at {path}: {actual} vs {expected}"
        ),
    }
    Ok(delta)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn checks_nested_counts_and_split_identity_even_if_score_agrees() -> Result<()> {
        let snapshot =
            json!({"test_csv_sha256":"a", "models":[{"score":0.8,"confusion":[[0,2],[1,1]]}]});
        let mut run = snapshot.clone();
        run["models"][0]["score"] = json!(0.800000000000001);
        assert!(compare(&run, &snapshot, "run")? > 0.);
        for (pointer, value) in [
            ("/test_csv_sha256", json!("b")),
            ("/models/0/confusion/0/1", json!(1)),
            ("/models/0/score", json!(0.80001)),
            ("/models", json!([])),
        ] {
            let mut bad = run.clone();
            *bad.pointer_mut(pointer).unwrap() = value;
            assert!(compare(&bad, &snapshot, "run").is_err());
        }
        Ok(())
    }
}

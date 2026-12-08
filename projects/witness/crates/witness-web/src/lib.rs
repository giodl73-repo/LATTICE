//! Provider-neutral public fixture projection; no live session capture.
use witness_core::{HarnessEvent, HarnessEventKind as Kind, HarnessReplay};
fn fixture() -> HarnessReplay {
    let events = [
        (
            "bootstrap",
            Kind::BootstrapContext,
            "Load the public sample instructions",
            Some("sample:instructions"),
        ),
        (
            "intent",
            Kind::UserTurn,
            "Improve the sample search interface",
            None,
        ),
        (
            "read",
            Kind::FileRead,
            "Read the sample interface source",
            Some("sample:interface.rs"),
        ),
        (
            "edit",
            Kind::FileEdit,
            "Record a proposed interface edit and validation obligation",
            Some("sample:interface.rs"),
        ),
        (
            "validate",
            Kind::Validation,
            "Attach passing fixture validation evidence",
            None,
        ),
        (
            "checkpoint",
            Kind::Checkpoint,
            "Save the sample checkpoint and its receipts",
            None,
        ),
        (
            "rehydrate",
            Kind::Rehydrate,
            "Resume from the sample checkpoint",
            None,
        ),
    ];
    HarnessReplay {
        fixture: "public-browser-sample",
        substrate: "typed public event projection",
        active_cut: "sample:active",
        checkpoint: "sample:checkpoint",
        rehydrated_cut: "sample:resumed",
        frontier_count: 0,
        events: events
            .into_iter()
            .map(|(id, kind, summary, source_pointer)| HarnessEvent {
                id,
                kind,
                summary,
                source_pointer,
                receipt: id,
            })
            .collect(),
    }
}
pub fn frame(step: usize) -> Result<String, String> {
    let mut replay = fixture();
    let total = replay.event_count();
    if step > total {
        return Err("Choose a replay step between 0 and 7".into());
    }
    replay.events.truncate(step);
    if step < 6 {
        replay.checkpoint = "not yet checkpointed";
    }
    if step < 7 {
        replay.rehydrated_cut = "not yet resumed";
    }
    if step == 0 {
        replay.active_cut = "not yet started";
    }
    let mut value: serde_json::Value =
        serde_json::from_str(&replay.to_json()).map_err(|e| e.to_string())?;
    value["step"] = step.into();
    value["total_steps"] = total.into();
    value["validation_attached"] = (step >= 5).into();
    value["validation_owed"] = (step == 4).into();
    value["scope"] =
        "synthetic fixture projection; no closure execution or live provider data".into();
    serde_json::to_string(&value).map_err(|e| e.to_string())
}
#[cfg(feature = "wasm")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn frame_json(step: usize) -> Result<String, wasm_bindgen::JsValue> {
    frame(step).map_err(|e| wasm_bindgen::JsValue::from_str(&e))
}
/// Carry an algebra result beside an unchanged synthetic frame.
pub fn lattice_handoff(step: usize, raw: &str) -> Result<String, String> {
    if raw.len() > 65_536 {
        return Err("Choose a LATTICE algebra result up to 64 KiB.".into());
    }
    let result: serde_json::Value =
        serde_json::from_str(raw).map_err(|_| "The selected file is not a JSON result.")?;
    let valid_hash = |key: &str| {
        result["result"][key]
            .as_str()
            .and_then(|value| value.strip_prefix("lattice-stable-v1:"))
            .is_some_and(|hash| hash.len() == 16 && hash.bytes().all(|b| b.is_ascii_hexdigit()))
    };
    if result["schema"] != "lattice.browser.v1"
        || result["synthetic"] != true
        || !matches!(result["operation"].as_str(), Some("meet" | "join"))
        || !result["budget"]
            .as_u64()
            .is_some_and(|n| (3..=8).contains(&n))
        || !result["result"]["receipts"].is_array()
        || !valid_hash("cut_hash")
        || !valid_hash("receipt_hash")
    {
        return Err("Choose a synthetic algebra result exported by the LATTICE workbench.".into());
    }
    let frame: serde_json::Value =
        serde_json::from_str(&frame(step)?).map_err(|error| error.to_string())?;
    Ok(serde_json::json!({
        "schema": "witness.lattice-handoff.v1",
        "frame": frame,
        "lattice_result": result,
        "scope": "Caller-supplied synthetic context. This attachment does not verify receipt hashes or satisfy validation owed by the replay."
    }).to_string())
}

#[cfg(feature = "wasm")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn lattice_handoff_json(step: usize, raw: &str) -> Result<String, wasm_bindgen::JsValue> {
    lattice_handoff(step, raw).map_err(|error| wasm_bindgen::JsValue::from_str(&error))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lattice_attachment_preserves_the_receipt_and_validation_obligation() {
        let result = serde_json::json!({
            "schema": "lattice.browser.v1", "synthetic": true, "operation": "join",
            "budget": 5, "result": {"receipts": [], "cut_hash": "lattice-stable-v1:0123456789abcdef",
            "receipt_hash": "lattice-stable-v1:0123456789abcdef"}
        });
        let handoff: serde_json::Value =
            serde_json::from_str(&lattice_handoff(4, &result.to_string()).unwrap()).unwrap();
        assert_eq!(handoff["lattice_result"], result);
        assert_eq!(handoff["frame"]["validation_owed"], true);
        assert!(lattice_handoff(4, "{}").is_err());
        assert!(lattice_handoff(4, &" ".repeat(65_537)).is_err());
    }

    #[test]
    fn prefix_counts_and_obligations_follow_events() {
        for step in 0..=7 {
            let v: serde_json::Value = serde_json::from_str(&frame(step).unwrap()).unwrap();
            assert_eq!(v["event_count"], step);
            assert_eq!(v["receipt_count"], step);
            assert_eq!(v["events"].as_array().unwrap().len(), step);
        }
        let edited: serde_json::Value = serde_json::from_str(&frame(4).unwrap()).unwrap();
        assert_eq!(edited["validation_owed"], true);
        assert_eq!(edited["source_pointer_count"], 3);
        assert_eq!(edited["checkpoint"], "not yet checkpointed");
        let done: serde_json::Value = serde_json::from_str(&frame(7).unwrap()).unwrap();
        assert_eq!(done["validation_attached"], true);
        assert_eq!(done["rehydrated_cut"], "sample:resumed");
        assert!(frame(8).is_err());
    }
}

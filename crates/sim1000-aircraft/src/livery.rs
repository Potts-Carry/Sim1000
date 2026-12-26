// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The one livery of the aircraft: plain white, with the registration of no real aircraft.

use serde_json::{Map, Value, json};

use crate::aircraft::{AIRFRAME, EQUIPMENT, ID, MODEL_ROOT, NAME, SET_FILE};

/// The file that describes the livery.
pub(crate) const LIVERY_FILE: &str = "Models/Liveries/plain.xml";
/// What the list of liveries calls this one.
const LIVERY_ID: &str = "plain";
/// The name of the livery.
const TITLE: &str = "Plain white";
/// What stands in place of a registration.
const TAIL: &str = "SIM1000";
/// The colour, as the model has it.
const WHITE: [f64; 3] = [0.89, 0.9, 0.91];

/// Every text in `value`, however deep: in a list of liveries, all files are among them.
pub(crate) fn texts(value: &Value) -> Vec<&str> {
    match value {
        Value::String(text) => vec![text],
        Value::Array(items) => items.iter().flat_map(texts).collect(),
        Value::Object(fields) => fields.values().flat_map(texts).collect(),
        _ => Vec::new(),
    }
}

/// Whether `value` names one of the two files with a description: that of the aircraft or that of a
/// livery.
fn describes(value: &Value) -> bool {
    value.as_str().is_some_and(|text| text.ends_with(".xml"))
}

/// The list of liveries with this one alone, in the form of the simulator's list `base`. Nothing if
/// `base` has no livery to take the form from.
pub(crate) fn catalog(base: &Value) -> Option<Value> {
    let form = base.get("liveries")?.as_array()?.first()?.as_object()?;
    let mut list = Map::new();
    for (field, value) in base.as_object()? {
        let own = match field.as_str() {
            "aircraft_id" => json!(ID),
            "default_livery" => json!(LIVERY_ID),
            "dlc_mount_point" => json!(format!("dlc/liveries/{ID}")),
            "liveries" => json!([livery(form)]),
            // By these the simulator would count it among the aircraft that it was made from.
            "family" | "family_name" => continue,
            _ if describes(value) => json!(SET_FILE),
            _ => value.clone(),
        };
        list.insert(field.clone(), own);
    }
    Some(Value::Object(list))
}

/// This livery, with the fields of the simulator's livery `form`.
fn livery(form: &Map<String, Value>) -> Value {
    let mut fields = Map::new();
    for (field, value) in form {
        let own = match field.as_str() {
            "id" => json!(LIVERY_ID),
            "name" => json!(TITLE),
            "variant" => json!(NAME),
            "tail_code" => json!(TAIL),
            "usd_root_layer" => json!(MODEL_ROOT),
            "usd_sublayers" => json!([EQUIPMENT, AIRFRAME]),
            "upper_rgb" | "lower_rgb" | "accent_rgb" => json!(WHITE),
            // The lettering and the stripes of the simulator's livery.
            "livery_spec_path" => continue,
            _ if describes(value) => json!(LIVERY_FILE),
            _ if value.is_string() => json!(""),
            _ => value.clone(),
        };
        fields.insert(field.clone(), own);
    }
    Value::Object(fields)
}

/// The text of [`LIVERY_FILE`].
pub(crate) fn description() -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<PropertyList>
  <sim>
    <model>
      <livery>
        <id type="string">{LIVERY_ID}</id>
        <name type="string">{TITLE}</name>
        <tail_code type="string">{TAIL}</tail_code>
      </livery>
    </model>
  </sim>
</PropertyList>
"#
    )
}

/// The text of [`SET_FILE`], which names the aircraft and its livery.
pub(crate) fn set_file() -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<PropertyList>
  <sim>
    <description>{NAME}</description>
    <flight-model>jsb</flight-model>
    <model>
      <path>{MODEL_ROOT}</path>
      <livery>
        <file type="string">{LIVERY_ID}</file>
      </livery>
    </model>
  </sim>
</PropertyList>
"#
    )
}

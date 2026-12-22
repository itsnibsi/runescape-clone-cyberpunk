//! What the editors' documents share on the way to Godot: values, paths, problems, and how saving and undoing went.

use godot::prelude::*;
use shared::data_edit::{Array, InlineTable, Problem, Recovery, SaveReport, Step, Value};

pub fn strings<S: AsRef<str>>(of: impl IntoIterator<Item = S>) -> PackedStringArray {
    of.into_iter().map(|s| GString::from(s.as_ref())).collect()
}

pub fn why(done: Result<(), String>) -> GString {
    done.err().map_or_else(GString::new, |e| e.as_str().into())
}

pub fn to_variant(value: &Value) -> Variant {
    match value {
        Value::String(s) => s.value().to_variant(),
        Value::Integer(n) => n.value().to_variant(),
        Value::Float(f) => f.value().to_variant(),
        Value::Boolean(b) => b.value().to_variant(),
        Value::Datetime(d) => d.value().to_string().to_variant(),
        Value::Array(list) => list
            .iter()
            .map(to_variant)
            .collect::<VarArray>()
            .to_variant(),
        Value::InlineTable(table) => {
            let mut out = VarDictionary::new();
            for (name, value) in table {
                out.set(name, &to_variant(value));
            }
            out.to_variant()
        }
    }
}

pub fn from_variant(value: &Variant) -> Result<Value, String> {
    Ok(match value.get_type() {
        VariantType::BOOL => value.to::<bool>().into(),
        VariantType::INT => value.to::<i64>().into(),
        VariantType::FLOAT => value.to::<f64>().into(),
        VariantType::STRING | VariantType::STRING_NAME => value.to_string().into(),
        VariantType::ARRAY => {
            let list = value.to::<VarArray>();
            let items: Result<Array, String> =
                list.iter_shared().map(|v| from_variant(&v)).collect();
            Value::Array(items?)
        }
        VariantType::PACKED_STRING_ARRAY => {
            let list = value.to::<PackedStringArray>();
            Value::Array(list.as_slice().iter().map(ToString::to_string).collect())
        }
        VariantType::DICTIONARY => Value::InlineTable(table_of(&value.to::<VarDictionary>())?),
        other => return Err(format!("a {other:?} cannot be written")),
    })
}

pub fn table_of(fields: &VarDictionary) -> Result<InlineTable, String> {
    let mut table = InlineTable::new();
    for (name, value) in fields.iter_shared() {
        table.insert(name.to_string().as_str(), from_variant(&value)?);
    }
    Ok(table)
}

/// Field names and places in lists.
pub fn path_of(path: &VarArray) -> Result<Vec<Step>, String> {
    path.iter_shared()
        .map(|step| match step.get_type() {
            VariantType::INT => usize::try_from(step.to::<i64>())
                .map(Step::At)
                .map_err(|_| "there is no place before the first".to_string()),
            _ => Ok(Step::Field(step.to_string())),
        })
        .collect()
}

pub fn problem_dict(problem: &Problem) -> Variant {
    vdict! {
        "severity" => if problem.error { "error" } else { "warning" },
        "file" => problem.file.as_str(),
        "line" => i64::from(problem.line.unwrap_or(0)),
        "key" => problem.key.as_deref().unwrap_or_default(),
        "message" => problem.message.as_str(),
    }
    .to_variant()
}

/// `{label, error}`; both empty when there was nothing to undo.
pub fn stepped(done: Result<Option<String>, String>) -> VarDictionary {
    let (label, error) = match done {
        Ok(label) => (label.unwrap_or_default(), String::new()),
        Err(error) => (String::new(), error),
    };
    vdict! { "label" => label.as_str(), "error" => error.as_str() }
}

/// `{when (seconds since 1970), files, stale}`, or empty.
pub fn recovery(left: Option<Recovery>) -> VarDictionary {
    left.map_or_else(VarDictionary::new, |left| {
        vdict! {
            "when" => i64::try_from(left.when / 1000).unwrap_or(0),
            "files" => &strings(&left.files),
            "stale" => left.stale,
        }
    })
}

/// `{ok, error, written, conflicts, problems, new_ids, retired}`.
pub fn saved(report: &SaveReport) -> VarDictionary {
    let problems: VarArray = report.problems.iter().map(problem_dict).collect();
    vdict! {
        "ok" => report.ok,
        "error" => report.error.as_str(),
        "written" => &strings(&report.written),
        "conflicts" => &strings(&report.conflicts),
        "problems" => &problems,
        "new_ids" => &strings(&report.new_ids),
        "retired" => &strings(&report.retired),
    }
}

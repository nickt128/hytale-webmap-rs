use serde_json::map::Entry;
use serde_json::Value;

pub mod block_fluid;
pub mod block_type;
pub mod server_item;
pub mod texture_def;
mod state_definition;

pub fn merge_with_parent(a: &mut Value, b: Value) {
    if let Value::Object(a) = a
        && let Value::Object(b) = b
    {
        for (k, v) in b {
            match a.entry(k.clone()) {
                Entry::Occupied(a) => {
                    if a.get().is_object() {
                        merge_with_parent(a.into_mut(), v.clone());
                    }
                },
                Entry::Vacant(a) => {
                    merge_with_parent(a.insert(Value::Null), v.clone());
                }
            }
        }

        return;
    }

    *a = b;
}

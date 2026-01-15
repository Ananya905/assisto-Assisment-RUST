use serde_json::Value;

fn has_path(v: &Value, path: &str) -> bool {
    let mut cur = v;
    for key in path.split('.') {
        match cur.get(key) {
            Some(next) => cur = next,
            None => return false,
        }
    }
    true
}

fn main() {
    let data: Value = serde_json::from_str(r#"{"a":{"b":1}}"#).unwrap();

    println!("{}", has_path(&data, "a.b")); // true
    println!("{}", has_path(&data, "a.c")); // false
}

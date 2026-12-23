//! Checks `keys.set` requests: `{"ops":[{"op":"keys.set", …}]}` on standard input.
//! `--usage` prints the one-line forms and `--schema` the JSON Schema instead.

use mds_agent::args::{read, usage, Arg, Types};
use mds_agent::error::{At, Errors};
use mds_agent::spec::KeysSet;
use serde_json::{json, Value};

fn main() {
    let shown = match std::env::args().nth(1).as_deref() {
        Some("--usage") => {
            let mut types = Types::new();
            println!("{}", usage::<KeysSet>("keys.set", &mut types));
            types
                .iter()
                .for_each(|(name, form)| println!("  {name} = {form}"));
            return;
        }
        Some("--schema") => KeysSet::schema(),
        _ => check(serde_json::from_reader(std::io::stdin()).expect("standard input is JSON")),
    };
    println!("{shown:#}");
}

fn check(mut request: Value) -> Value {
    let mut errors = Errors::default();
    let mut read_back = Vec::new();
    let ops = At::Key(&At::Root, "ops");
    let list = request["ops"].as_array_mut().expect("ops is an array");
    for (i, op) in list.iter_mut().enumerate() {
        op.as_object_mut().and_then(|op| op.remove("op"));
        let read = read::<KeysSet>("keys.set", op, &At::Index(&ops, i), &mut errors);
        read_back.extend(read.map(|args| KeysSet::json(&args)));
    }
    if errors.total() > 0 {
        return errors.to_json();
    }
    json!({ "ok": true, "ops": read_back })
}

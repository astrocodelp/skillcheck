use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
enum Reply {
    Created(Created),
    Existing(Existing),
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Created {
    item_id: String,
    size_bytes: u64,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Existing {
    item_id: String,
}

fn main() -> Result<(), serde_json::Error> {
    let a = r#"{"created": {"itemId": "a1", "sizeBytes": 3}}"#;
    let b = r#"{"existing": {"itemId": "b2"}}"#;
    for text in [a, b] {
        match serde_json::from_str::<Reply>(text)? {
            Reply::Created(c) => println!("created {} ({} bytes)", c.item_id, c.size_bytes),
            Reply::Existing(e) => println!("existing {}", e.item_id),
        }
    }
    Ok(())
}

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
struct Paragraph {
    name: String,
}

#[derive(Serialize, Deserialize)]
struct Article {
    title: String,
    author: String,
    paragraph: Vec<Paragraph>,
}

fn main() {
    let json = r#"
    {
        "title": "To kill a monkey",
        "author": "Kemi Adetiba",
        "paragraph":[
            { "name": "Starting plot" },
            { "name": "body of the paragraph" },
            { "name": "end of the paragraph" }
        ]
    }"#;

    let parsed = read_json_typed(json);
    println!("\n\n The name of the first paragraph is: {}", parsed.paragraph[0].name);
}

fn read_json_typed(raw_json: &str) -> Article {
    let parsed = serde_json::from_str(raw_json).unwrap();
    return parsed
}

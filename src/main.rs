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
    println!(
        "\n\n The name of the first paragraph is: {}\n\n",
        parsed.paragraph[0].name
    );

    // Convert structs to JSON
    let article = Article {
        title: String::from("How to work with json in Rust"),
        author: "John doe".to_string(),
        paragraph: vec![
            Paragraph {
                name: String::from("First sentence"),
            },
            Paragraph {
                name: String::from("Body of paragraph"),
            },
        ],
    };

    let json = serde_json::to_string(&article).unwrap();
    println!("JSON string: {}", json);
}

fn read_json_typed(raw_json: &str) -> Article {
    let parsed = serde_json::from_str(raw_json).unwrap();
    return parsed;
}

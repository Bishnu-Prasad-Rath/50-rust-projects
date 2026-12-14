use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
struct Paragraph {
    name: String,
}

#[derive(Serialize, Deserialize)]
struct Article {
    article: String,
    author: String,
    paragraph: Vec<Paragraph>,
}

fn main() {
    let article: Article = Article {
        article: String::from("How to work with json in RUST"),
        author: String::from("Bishnu"),
        paragraph: vec![
            Paragraph {
                name: String::from("First sentence"),
            },
            Paragraph {
                name: String::from("Body of the paragraph"),
            },
            Paragraph {
                name: String::from("End Sentence"),
            },
        ],
    };

    let json = serde_json::to_string(&article).unwrap();
    println!("The json is: {}", json);
}

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Heading,
    Text,
    Item,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Block {
    pub kind: Kind,
    pub text: String,
}

pub fn decode(text: &str) -> String {
    let mut text = text.to_string();
    for (code, sign) in [("&nbsp;", " "), ("&quot;", "\""), ("&#39;", "'"), ("&lt;", "<"), ("&gt;", ">"), ("&amp;", "&")] {
        text = text.replace(code, sign);
    }
    text
}

pub fn blocks(html: &str) -> Vec<Block> {
    let mut found = Vec::new();
    let mut kind = Kind::Text;
    let mut text = String::new();
    for (index, piece) in html.split('<').enumerate() {
        let (tag, rest) = if index == 0 { ("", piece) } else { piece.split_once('>').unwrap_or((piece, "")) };
        let closing = tag.starts_with('/');
        let name = tag.trim_start_matches('/').split([' ', '/', '\n']).next().unwrap_or_default().to_ascii_lowercase();
        let heading = matches!(name.as_str(), "h1" | "h2" | "h3" | "h4" | "h5" | "h6");
        if heading || matches!(name.as_str(), "br" | "p" | "div" | "ul" | "ol" | "li") {
            finish(&mut found, kind, &mut text);
        }
        if heading || name == "li" {
            kind = match closing {
                true => Kind::Text,
                false if heading => Kind::Heading,
                false => Kind::Item,
            };
        }
        text.push_str(rest);
    }
    finish(&mut found, kind, &mut text);
    found
}

fn finish(found: &mut Vec<Block>, kind: Kind, text: &mut String) {
    let words = decode(text).split_whitespace().collect::<Vec<_>>().join(" ");
    text.clear();
    if !words.is_empty() {
        found.push(Block { kind, text: words });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_a_description_into_blocks() {
        let html = "Intro &amp; more<br /><br>\n<h2 class=\"bb_tag\">Play</h2><p>One <strong>two</strong><img src=\"x\"></p><ul><li><p>First</p></li><li>Second</ul></li>End";
        let found: Vec<(Kind, String)> = blocks(html).into_iter().map(|block| (block.kind, block.text)).collect();
        let expected = [
            (Kind::Text, "Intro & more"),
            (Kind::Heading, "Play"),
            (Kind::Text, "One two"),
            (Kind::Item, "First"),
            (Kind::Item, "Second"),
            (Kind::Text, "End"),
        ];
        assert_eq!(found, expected.map(|(kind, text)| (kind, text.to_string())));
        assert!(blocks("<img src=\"a\"").is_empty());
    }
}

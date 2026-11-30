
use std::collections::HashMap;
use crate::calculate_frequencies;

// Een node in de Huffman-boom
pub struct Node {
    pub character: Option<char>,
    pub freq: usize,
    pub left: Option<Box<Node>>,
    pub right: Option<Box<Node>>,
}

impl Node {
    pub fn new(character: Option<char>, freq: usize) -> Node {
        Node {
            character,
            freq,
            left: None,
            right: None,
        }
    }
}


fn build_huffman_tree(frequencies: &HashMap<char, usize>) -> Option<Box<Node>> {
    let mut nodes: Vec<Node> = Vec::new();

    for (&character, &freq) in frequencies {
        nodes.push(Node::new(Some(character), freq));
    }

    if nodes.is_empty() {
        return None;
    }

    while nodes.len() > 1 {
        nodes.sort_by_key(|node| node.freq);

        let left = nodes.remove(0);
        let right = nodes.remove(0);


        let merged = Node {
            character: None,
            freq: left.freq + right.freq,
            left: Some(Box::new(left)),
            right: Some(Box::new(right)),
        };

        nodes.push(merged);
    }

    nodes.pop().map(Box::new)
}

fn generate_huffman_codes(
    node: &Node,
    current_code: String,
    codes: &mut HashMap<char, String>,
) {
    if let Some(character) = node.character {
        // Bij één unieke letter zou de code anders leeg zijn
        let code = if current_code.is_empty() {
            "0".to_string()
        } else {
            current_code
        };

        codes.insert(character, code);
        return;
    }

    if let Some(left) = &node.left {
        generate_huffman_codes(
            left,
            format!("{}0", current_code),
            codes,
        );
    }

    if let Some(right) = &node.right {
        generate_huffman_codes(
            right,
            format!("{}1", current_code),
            codes,
        );
    }
}

// 4. Huffman-encoding
fn huffman_encoding(word: &str) -> HashMap<char, String> {
    let frequencies = calculate_frequencies::main(word);

    let root = build_huffman_tree(&frequencies);

    let mut codes = HashMap::new();

    if let Some(root) = root {
        generate_huffman_codes(&root, String::new(), &mut codes);
    }

    codes
}

pub fn  main() {
    let word = "lossless";

    let codes = huffman_encoding(word);
    let mut encoded_word = String::new();

    for character in word.chars() {
        if let Some(code) = codes.get(&character) {
            encoded_word.push_str(code);
        }
    }

    println!("Originele tekst: {}", word);
    println!("Huffman-codes:");

    for (character, code) in &codes {
        println!("{}: {}", character, code);
    }

    println!("Encoded tekst: {}", encoded_word);
}

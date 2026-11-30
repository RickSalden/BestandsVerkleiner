use std::collections::HashMap;
use crate::test::Node;
use crate::json_models::json_key_references::{CompleteGroup, Group};

pub fn main(
    node: &Node,
    current_code: String,
    codes: &mut HashMap<char, String>,
) {
    if let Some(character) = node.character {
        let code = if current_code.is_empty() {
            "0".to_string()
        } else {
            current_code
        };

        codes.insert(character, code);

        return;
    }

    if let Some(left) = &node.left {
        main(
            left,
            format!("{}0", current_code),
            codes,
        );
    }

    if let Some(right) = &node.right {
        main(
            right,
            format!("{}1", current_code),
            codes,
        );
    }
}

// Genereer de JSON Group vanuit de HashMap
pub fn generate_group(codes: &HashMap<char, String>) -> Group {
    let mut group = Group {
        group: Vec::new(),
    };

    for (key, bites) in codes {
        group.group.push(CompleteGroup {
            key: *key,
            bites: bites.clone(),
        });
    }

    group
}
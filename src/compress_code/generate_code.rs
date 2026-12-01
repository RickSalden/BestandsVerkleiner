use std::collections::HashMap;
use crate::structs::build_three::Node;

// searched the right way to te letter
// and save that route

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

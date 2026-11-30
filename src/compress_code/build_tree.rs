use std::collections::HashMap;

pub fn main(frequencies: &HashMap<char, usize>) -> Option<Box<crate::structs::test::Node>> {
    let mut nodes: Vec<crate::structs::test::Node> = Vec::new();

    for (&character, &freq) in frequencies {
        nodes.push(crate::structs::test::Node::new(Some(character), freq));
    }

    if nodes.is_empty() {
        return None;
    }

    while nodes.len() > 1 {
        nodes.sort_by_key(|node| node.freq);

        let left = nodes.remove(0);
        let right = nodes.remove(0);


        let merged = crate::structs::test::Node {
            character: None,
            freq: left.freq + right.freq,
            left: Some(Box::new(left)),
            right: Some(Box::new(right)),
        };

        nodes.push(merged);
    }

    nodes.pop().map(Box::new)
}

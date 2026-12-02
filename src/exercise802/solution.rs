use std::ptr::slice_from_raw_parts;

pub struct Solution {}
impl Solution {

    pub fn eventual_safe_nodes(graph: Vec<Vec<i32>>) -> Vec<i32> {
        get_safe_nodes(&graph)
    }
}

fn is_terminal_node(graph: &Vec<Vec<i32>>, node: i32, visited: &mut Vec<i32>,
                    terminal_nodes: &Vec<i32>) -> bool {
    assert!(node >= 0 && node < graph.len() as i32);
    if (terminal_nodes.contains(&node)) {
        return true;
    }
    for next in &graph[node as usize] {
        if visited.contains(&next) && !terminal_nodes.contains(&next) {
            return false;
        }
        visited.push(node);
        if !is_terminal_node(graph, *next, visited, terminal_nodes) {
            return false;
        }
        visited.pop();
    }
    true
}

pub fn get_safe_nodes(graph: &Vec<Vec<i32>>) -> Vec<i32> {
    let terminal_nodes = (0..graph.len())
        .filter(|&node| graph[node].is_empty())
        .map(|node| node as i32)
        .collect::<Vec<i32>>();
    let mut safe_nodes = Vec::new();
    for node in 0..graph.len() {
        let mut visited = Vec::new();
        if is_terminal_node(graph, node as i32, &mut visited, &terminal_nodes) {
            safe_nodes.push(node as i32);
        }
    }
    safe_nodes
}

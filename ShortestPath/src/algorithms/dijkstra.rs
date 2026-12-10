use crate::graph::{Color, Graph};
use crate::graph_quick_sort::quick_sort;

fn shortest_path(start: usize, goal: usize, graph: &mut Graph){
    let mut tbi: Vec<usize> = Vec::new();
    graph.vertices[start].color = Color::Grey;
    graph.vertices[start].weight = 0;
    tbi.push(start);
    while !tbi.is_empty(){
        quick_sort(&mut tbi, graph);
        let v = tbi.remove(0);

        let v_weight = graph.vertices[v].weight;
        let edges = graph.vertices[v].edges.clone();

        for edge in edges{
            let v_prime = edge.to;
            let new_weight = graph.vertices[v].weight + edge.weight;

            match (graph.vertices[v_prime].color) {
                Color::White => {graph.vertices[v_prime].color = Color::Grey;
                                 graph.vertices[v_prime].weight = new_weight;}
                Color::Grey  => {if graph.vertices[v_prime].weight > new_weight{
                                    graph.vertices[v_prime].weight = new_weight;
                                }}
                Color::Black => {}
            }
        }
        graph.vertices[v].color = Color::Black;
    }

} 
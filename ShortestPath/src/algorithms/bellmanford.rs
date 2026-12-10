use crate::graph::{self, Color, Graph};

pub fn shortest_path(start: usize, graph: &mut Graph){
    if graph.vertices.len() == 0 {
        return;
    }

    for vertex in &mut graph.vertices {
        vertex.weight = u32::MAX;
    }
    graph.vertices[start].weight = 0;

    for i in 0..graph.vertices.len()-1{
        for v in 0..graph.vertices.len(){
            if graph.vertices[v].weight == u32::MAX{
                continue;
            }
            let edges = graph.vertices[v].edges.clone();
            for edge in edges{
                let v_prime = edge.to;
                let new_weight = graph.vertices[v].weight + edge.weight;
                if graph.vertices[v_prime].weight > new_weight{
                    graph.vertices[v_prime].weight = new_weight;
                }
            }
        }
    }
}
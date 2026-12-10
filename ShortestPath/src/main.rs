mod graph;
mod graph_quick_sort;
mod algorithms;

use graph::{Color, Graph};

fn main() {
    let mut graph = Graph::new();

    let labels = ['A', 'B', 'C', 'D', 'E', 'F', 'G', 'H'];
    for _ in 0..labels.len() {
        graph.add_vertex(Color::White);
    }

    let (a, b, c, d, e, f, g, h) = (0, 1, 2, 3, 4, 5, 6, 7);

    graph.add_edge(a, b, 3);
    graph.add_edge(a, c, 4);
    graph.add_edge(a, e, 5);
    graph.add_edge(b, c, 1);
    graph.add_edge(b, d, 4);
    graph.add_edge(c, d, 2);
    graph.add_edge(d, h, 9);
    graph.add_edge(e, f, 1);
    graph.add_edge(f, g, 1);
    graph.add_edge(g, h, 1);

    let mut graph_dijkstra = graph.clone();
    let mut graph_bellman = graph;

    let start_dijkstra = std::time::Instant::now();
    algorithms::dijkstra::shortest_path(a, &mut graph_dijkstra);
    let duration_dijkstra = start_dijkstra.elapsed();

    let start_bellman = std::time::Instant::now();
    algorithms::bellmanford::shortest_path(a, &mut graph_bellman);
    let duration_bellman = start_bellman.elapsed();

    
    println!("=== Dijkstra ===");
    for (i, vertex) in graph_dijkstra.vertices.iter().enumerate() {
        println!(
            "Vertex {}: weight = {}, color = {:?}",
            labels[i], vertex.weight, vertex.color
        );
    }
    println!("{:?}", duration_dijkstra);

    println!("\n=== Bellman-Ford ===");
    for (i, vertex) in graph_bellman.vertices.iter().enumerate() {
        println!("Vertex {}: weight = {}", labels[i], vertex.weight);
    }
    println!("{:?}", duration_bellman);



}
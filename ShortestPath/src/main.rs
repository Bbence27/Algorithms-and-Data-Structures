pub enum Color{
    White,
    Grey, 
    Black
}

pub struct Edge{
    pub to: usize,
    pub weight: u32
}

pub struct Vertex{
    pub color: Color,
    pub edges: Vec<Edge>,
    pub weight: u32
}

pub struct Graph{
    pub vertices: Vec<Vertex> 
}

impl Graph{
    fn new() -> Self{
        Self{ vertices: Vec::new()}
    }

    fn add_vertex(&mut self, color: Color){
        self.vertices.push(
            Vertex{
                color,
                edges: Vec::new(),
                weight: 0
            }
        )
    }

    fn add_edge(&mut self, from: usize, to: usize, weight: u32) {
        self.vertices[from].edges.push(
            Edge{
                to, 
                weight
            }
        )
    }
    pub fn add_undirected_edge(&mut self, a: usize, b: usize, weight: u32) {
        self.add_edge(a, b, weight);
        self.add_edge(b, a, weight);
    }
}
fn main() {
    println!("Hello, world!");
}

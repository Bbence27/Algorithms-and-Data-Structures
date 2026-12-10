#[derive(Debug, Clone, Copy, PartialEq, Eq)]

pub enum Color{
    White,
    Grey, 
    Black
}

#[derive(Debug, Clone)]
pub struct Edge{
    pub to: usize,
    pub weight: u32
}

#[derive(Debug, Clone)]
pub struct Vertex{
    pub color: Color,
    pub edges: Vec<Edge>,
    pub weight: u32
}

#[derive(Debug, Clone)]
pub struct Graph{
    pub vertices: Vec<Vertex> 
}

impl Graph{
    pub fn new() -> Self{
        Self{ vertices: Vec::new()}
    }

    pub fn add_vertex(&mut self, color: Color){
        self.vertices.push(
            Vertex{
                color,
                edges: Vec::new(),
                weight: 0
            }
        )
    }

    pub fn add_edge(&mut self, from: usize, to: usize, weight: u32) {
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
use crate::graph::Graph;

pub fn quick_sort(arr: &mut [usize], graph: &Graph) {
    if arr.len() <= 1 {
        return;
    }

    let pivot_index = partition(arr, graph);
    quick_sort(&mut arr[0..pivot_index], graph);
    quick_sort(&mut arr[pivot_index + 1..], graph);
}

fn partition(arr: &mut [usize], graph: &Graph) -> usize {
    let last = arr.len() - 1;
    let pivot = graph.vertices[arr[last]].weight;
    let mut i = 0;

    for j in 0..last {
        if graph.vertices[arr[j]].weight <= pivot {
            arr.swap(i, j);
            i += 1;
        }
    }

    arr.swap(i, last);
    i
}
use crate::graph::Graph;

fn quick_sort(arr: &mut [(u32, usize, color)]){
    if arr.len() <= 1{
        return;
    }

    let pivot_index = partition(arr);
    quick_sort(&mut arr[0..pivot_index]);
    quick_sort(&mut arr[pivot_index+1..arr.len()-1])

}

fn partition(arr: &mut [(u32, usize, color)]) -> usize{
    let pivot = arr[arr.len()-1].0;
    let mut i = 0;

    for j in 0..arr.len()-1{
        if arr[j].0 <= pivot{
            arr.swap(i,j);
            i += 1
        }

    }
    arr.swap(i,arr.len()-1);
    i
}
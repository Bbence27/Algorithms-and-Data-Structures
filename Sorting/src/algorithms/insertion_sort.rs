pub fn insertion_sort(arr: &mut [i32]){
    for n in 1..arr.len(){
        let mut in_place = false;
        let mut index = n;
        while !in_place && index > 0{
            if arr[index-1] <= arr[index]{
                in_place = true;
            }else{
                arr.swap(index-1, index);
                index -= 1;
            }
        }
    }
}
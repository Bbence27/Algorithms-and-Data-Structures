pub fn bubble_sort(arr: &mut [i32]){
    for i in 0..arr.len(){
        for n in 0..arr.len()-1-i{
            if arr[n] > arr[n+1]{
                arr.swap(n,n+1);
            }
        }
    }   
}   
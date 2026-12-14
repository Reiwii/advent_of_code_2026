
fn main(){
    let v: Vec<i32> = Vec::from([1,2,3,4,5]);
    let v1:i32 = v.iter().product();
    println!("{v:?}");
    println!("{v1:?}");
        

}

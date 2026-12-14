use std::{collections::HashMap, fs};
fn main(){
    let f = match fs::read_to_string("inputs/day1"){
        Err(err) => panic!("{err} wrong path"),
        Ok(text) => text
    };

    let mut map:HashMap<i32,i32> = HashMap::new();
    for id in f.lines(){
        let val = map.entry(id.parse().expect("not valid id")).or_default();
        *val +=1 
    }
    let mut flattened: Vec<(i32,i32)> = map.into_iter().collect();
    flattened.sort_by_key(|(_,b)| *b);
    let max_3: i32 = flattened.iter().rev().take(3).map(|(a,_)| a).product();
    let min_3: i32 = flattened.iter().take(3).map(|(a,_)| a).product();
    println!("max is {max_3}");
    println!("min is {min_3}");

    
}


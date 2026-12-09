use std::{collections::HashMap, fs};
fn main(){
    let f = match fs::read_to_string("inputs/day1"){
        Err(err) => panic!("{err} wrong path"),
        Ok(text) => text
    };
    let mut map:HashMap<&str,i32> = HashMap::new();
    for word in f.split("\n"){
        let val = map.entry(word).or_default();
        *val +=1 
    }
    let mut result: [&str;3] = ["" ;3];
    for (k,v) in map.iter(){
        let score1 = map.get(result[0]).unwrap();
        let score2 = map.get(result[1]).unwrap();
        let score3 = map.get(result[2]).unwrap();
        if v > score1{
            result[2] = result[1];
            result[1] = result[0];
            result[0] = k;
        } else if v > score2{
            result[2] = result[1];
            result[1] = k
        } else if v > score3{
            result[2] = k;
        }
    }
    println!("{:?}",result);

    let num1: i32 = result[0].trim().parse().unwrap();
    let num2: i32 = result[1].trim().parse().unwrap();
    let num3: i32 = result[2].trim().parse().unwrap();
    println!("{}",num1*num2*num3);
}


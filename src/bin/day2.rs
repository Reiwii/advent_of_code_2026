use std::{collections::HashMap, fs};
fn main(){
    let mut map :HashMap<char,u8> = HashMap::new();
    map.insert('r',1);
    map.insert('o',2);
    map.insert('y',3);
    map.insert('g',4);
    map.insert('b',5);
    map.insert('v',6);
    let f = fs::read_to_string("inputs/day2").expect("failed reading file");
    let mut trimmed = f.trim().to_string();
    if let Some(val)= trimmed.chars().next() && val!= 'r' {
        trimmed.insert(0,'r');
    }
    let mut chars = trimmed.chars().peekable();
    let mut distance:u32 = 0;
    while let Some(current_char) = chars.next(){
        let next_char = match chars.peek(){
            Some(char) => char,
            None => break
        };
        let next_val =  map.get(next_char).unwrap();
        let current_val = map.get(&current_char).unwrap();
        if current_val < next_val{
            distance += (next_val - current_val) as u32;
        } else if current_val > next_val{
            distance += (6 - current_val + next_val) as u32;
        } else {
            distance += 6
        }
    }
    println!("{distance}");







}

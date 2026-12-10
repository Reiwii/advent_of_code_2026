use std::{ collections::HashMap, fs, str::Chars};

fn get_char_value(c:char ) -> u8{
    match c {
        'r' => 1,
        'o' => 2,
        'y' => 3,
        'g' => 4,
        'b' => 5,
        'v' => 6,
        _ => 0
    }
}
fn main(){
    let f = fs::read_to_string("inputs/day2").expect("failed reading file");

    let file_trimmed = f.trim();
    let prefix_r = (!file_trimmed.starts_with("r")).then_some('r');
    let mut chars = prefix_r.into_iter().chain(file_trimmed.chars()).peekable();

    let mut distance:u32 = 0;
    while let Some(current_char) = chars.next(){
        let next_char = match chars.peek(){
            Some(char) => char,
            None => break
        };
        let next_val =  get_char_value(*next_char);
        let current_val =get_char_value(current_char);
        if current_val < next_val{
            distance += (next_val - current_val) as u32;
        } else if current_val > next_val{
            distance += (6 - current_val + next_val) as u32;
        } else {
            distance += 6
        }
    }
    println!("{distance}");
    // part2
    /* 
       to do this i count he occuranes of each instruction the order will always be r,v,b,g,y,o 
    so if r = 4,y =3 v = 1 it is 6 * 4 + 1* 5  + 3 * 3
    */
    let map = count_instructions(file_trimmed);
    let order = ['r','v','b','g','y','o'];
    let mut prev_char = 'r';
    let mut distance2:u32 = 0;
    for current_char in order.into_iter(){
        let num_of_occuranes = match map.get(&current_char){
            Some(num) => num,
            None => continue
        };
        if current_char == 'r'{
            distance2 += 6 * (*num_of_occuranes - 1);

        }else {
            distance2 += (6 + get_char_value(current_char) as u32 - get_char_value(prev_char) as u32) % 6 + 6 * (*num_of_occuranes - 1);
        }
        prev_char = current_char
    }
    println!("distance2 {distance2}")



}

fn count_instructions(instructions: &str) -> HashMap<char, u32>{
    let prefix_r = (!instructions.starts_with("r")).then_some('r');
    let chars = prefix_r.into_iter().chain(instructions.chars());

    let mut map:HashMap<char,u32> = HashMap::new();
    for char in chars{
        let val = map.entry(char).or_default();
        *val += 1
    }
    map
    

}

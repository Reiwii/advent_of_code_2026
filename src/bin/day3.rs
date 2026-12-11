/*
Plan: iterate over the rows if tree found look right for other trees when tree found,
calculate the distance between the two trees than look for a tree in the sames cols as the two trees
but in row below that is distance away
so if trees are in (1,1) and (1,10) than look at  (10,1) and (10,10) if there are trees its a square 

n = num_of_rows
m = num_of_cols
O(n^2m) so there is probably faster way 
*/

use std::fs;
fn read_forest(forest: &mut Vec<Vec<char>>, input_path: &str){
    let f = fs::read_to_string(input_path).expect("invalid path");
    for line in f.lines(){
        forest.push(line.chars().collect())
    }
}

fn main(){
    const INPUT_PATH: &str = "inputs/day3";
    let mut forest: Vec<Vec<char>> = Vec::new();
    read_forest(&mut forest,INPUT_PATH);
    let n = forest.len();
    let m = forest[0].len();
    let mut num_of_squares = 0;
    for i in 0..n{
        for j in 0..m{
            if forest[i][j] == '.'{continue}
            //found a tree now look for another one 
            for z in j+1..m{
                if forest[i][z] == '.'{continue}
                //found second tree - check below
                let distance = z-j;
                // check if its not out of bounds
                if i+distance >= n{break}
                // all good so check if there are trees in the bottom corners
                if forest[i+distance][j] == '#' && forest[i+distance][z] == '#'{num_of_squares +=1;}
            }
        }
    }
    println!("{num_of_squares}")
}


const COLORS: &str = "roygbv";


use std::{fs, println};


fn sort_by_color(program: String)-> String{

    let mut completed: String = String::new();

    let mut colorVec: Vec<char> = COLORS.chars().into_iter().collect();



        let sorted: Vec<char> = program
        .clone()
        .chars()
        .into_iter()
        .filter(|a| *a == COLORS.chars().nth(0).unwrap())
        .collect();
        let flattened: String = sorted.iter().cloned().collect::<String>();
                    
                    
            completed.push_str(&flattened);


       colorVec.reverse();

       let flattenrev: String = colorVec.iter().cloned().collect::<String>();
       let no_r: String = flattenrev[0..(flattenrev.len()-1)].to_string();

       
       for p in no_r.chars(){

        let sorted: Vec<char> = program
        .clone()
        .chars()
        .into_iter()
        .filter(|a| *a == p)
        .collect();
        let flattened: String = sorted.iter().cloned().collect::<String>();

        completed.push_str(&flattened);
                    



       }


    return completed;
}

fn distance(program: String) -> i64{

    let mut distance:i64 = 0;
   
    let mut oldspot: char = 'r';

    for p in program.chars(){

        if oldspot == p {
            distance += 6;
            continue;
        }
        distance += distance_color(oldspot, p);
        oldspot = p;
        
        
    }
    return distance;



}

fn distance_color(currentColor: char, nextColor: char) -> i64  {


        let mut full: String = String::new();



    
    let mut distance: i64 = 0;

    if let Some((_, remainder)) = COLORS.split_once(currentColor){
    let  remain: &str = remainder;
    full.push_str(remainder);
    full.push_str(&COLORS);

    if remain.contains(nextColor) {
        for c in remain.chars(){
            distance += 1;
            if c == nextColor {
                break;
            }

           
        }

    }else{
    for c in full.chars(){
        distance += 1;
        if c == nextColor{
            break;
        }
    }}



    }

    

    return distance;


    //return pos1
}
fn file_to_text() -> String{
     let path = concat!(env!("CARGO_MANIFEST_DIR"), "/ex.txt");
    let contents = fs::read_to_string(path).expect("bad");


    let program = contents.lines().collect();

    return program;
}

fn main() {
   let prog = file_to_text();
   let rearranged = sort_by_color(prog);
 let result:i64 = distance(rearranged);

    println!("{result:?}")


}



use std::fs;

enum Colors{
    red,
    orange,
    yellow,
    green,
    blue,
    violet,
}

fn distance(program: String) -> i64{

    let mut distance:i64 = 0;
    let mut currentColor: Colors = Colors::red;

    //calculate diff between roygbv (6 letters)
    for p in &program{
        match p
        
    }
    return distance;



}
fn file_to_text() -> String{
     let path = concat!(env!("CARGO_MANIFEST_DIR"), "/ex.txt");
    let contents = fs::read_to_string(path).expect("bad");


    let program = contents.lines().collect();

    return program;
}

fn main() {
    let prog = file_to_text();

    println!("{prog:?}")


}

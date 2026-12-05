
use std::collections::HashSet;
use std::collections::HashMap;


use std::fs;
fn find_threehash( fulllist: Vec<i64>) -> i64{

    let mut keymap: HashMap <i64, i64> = HashMap::new();
    

    for l in &fulllist{

        let count = count_repeat(fulllist.clone(), *l);

        keymap.insert(*l, count);
        
    }
    let mut top3: Vec <(i64,i64)> = Vec::new();

    for (num, key) in keymap{
        top3.push((num, key));
    }
    top3.sort_by_key(|num| num.1);
    //top3.reverse(); for part 1

    let  least: Vec<i64> = top3.into_iter().take(3).map(|a| a.0).collect();

    let mut prod = 1;
    for i in &least{
        prod *= i; 

    }
    
    return prod;
    
    
}


fn count_repeat(list :Vec<i64>, number: i64) -> i64{

    let mut seen: HashSet<i64> = HashSet::with_capacity(1);
    let mut counter:i64 = 0;
    seen.insert(number);

    for l in list{

        if seen.contains(&l){

            counter+=1;

        }
    }

    return counter;

}

fn text_to_list() -> Vec<i64> {

    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/result.txt");
    let contents = fs::read_to_string(path).expect("bad");

    let mut list: Vec<i64> = Vec::new();

    let to_read: Vec<String> = contents.lines().map(|a| a.to_string()).collect();  

    for n in to_read{

        let num = n.parse::<i64>().unwrap();


        list.push(num);

    }

    list

}
fn main() {

    let list = text_to_list();
   let result = find_threehash(list);
    println!("{result:?}");
}

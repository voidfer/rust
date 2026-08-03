use std::vec;


fn change(text: &mut String) {
    text.push_str("Language");
}

fn main() {
    // ownership copy int and move string,vec,hashmaps 
    //let s1  = String::from("Hello");
    //let s2 = s1;

    // borrowing - lend someone temporary
    //let s = string::from("Rust");
    //let len = calculate_length(&s);

    // mutable references  & immutable references
    let mut  s3 = String::from("Rust");
    change(&mut s3);

    // lifetimes
    // slices 

    // collections arrays[T; N], vec<T>
    let numbers = [10,20,30,40];

    let mut numbers  = Vec::new();
    numbers.push(10);
    numbers.push(20);
    numbers.pop(20);

    //iterators   for x in &v, for x in &mut v, for x in v 

}

// lifetimes
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
   if x.len() > y.len() {
      x 
   } else {
       y
   } 
}

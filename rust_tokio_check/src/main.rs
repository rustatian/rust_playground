use std::collections::HashMap;

fn main() {
    println!("Hello, world!");
    let first = "foo";
    let second = "bar";
    let ch = keep_only_first(first, second);
    for c in ch {
        println!("{c}");
    }
}

// non lexical lifetimes
pub fn get_or_insert_nll<'a>(map: &'a mut HashMap<String, u64>, key: &str) -> &'a mut u64 {
    // if let Some(v) = map.get_mut(key) {
    //     return v;
    // }

    map.entry(key.to_owned()).or_insert(0)
}

pub fn foo<'a>(map: &'a mut HashMap<i32, u64>, key: i32) -> &'a mut u64 {
    map.entry(key).or_insert(0)
}

pub fn keep_only_first<'a>(first: &'a str, _second: &str) -> impl Iterator<Item = char> + use<'a> {
    first.chars()
}

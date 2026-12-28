// Given a list of integers, use a vector and return the median (when sorted, the value in the middle position)
// and mode (the value that occurs most often; a hash map will be helpful here) of the list.

use std::collections::HashMap;

fn main() {
    println!("{}", median(vec![1, 2, 3]).unwrap_or(-1));
    println!("{}", median(vec![1, 2, 3, 4]).unwrap_or(-1));

    println!("{}", mode(vec![1, 2, 2, 2, 3, 3, 4]).unwrap_or(-1));
    println!("{}", mode(vec![1, 2, 3, 4]).unwrap_or(-1));
}

fn median(v: Vec<i32>) -> Option<i32> {
    if v.len() == 0 {
        return None;
    }

    let mut sorted = v.clone();
    sorted.sort_unstable();

    if v.len() % 2 == 0 {
        let i = v.len() / 2;
        return Some((sorted[i] + sorted[i - 1]) / 2);
    }

    let i = sorted.len() / 2;
    return Some(sorted[i]);
}

fn mode(v: Vec<i32>) -> Option<i32> {
    if v.len() == 0 {
        return None;
    }

    let mut m = HashMap::new();

    for value in &v {
        let e = m.entry(value).or_insert(0);
        *e += 1;
    }

    let mut entry: Option<(i32, i32)> = None;
    for (key, value) in m {
        if entry.is_none() {
            entry = Some((*key, value));
            continue;
        }

        if let Some((_, mode_value)) = entry {
            if value > mode_value {
                entry = Some((*key, value));
            }
        }
    }

    match entry {
        Some((key, _)) => Some(key),
        None => None,
    }
}

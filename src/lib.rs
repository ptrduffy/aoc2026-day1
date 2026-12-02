use std::collections::HashMap;


pub fn solve(ids: Vec<usize>) -> usize {
    let mut counts: HashMap<usize, usize> = HashMap::new();

    for id in ids {
        *counts.entry(id).or_insert(0) += 1;
    }

    let mut cvec: Vec<(usize, usize)> = counts.into_iter().collect();
    cvec.sort_by(|a, b| a.1.cmp(&b.1).reverse());

    println!("Sorted counts are: {cvec:?}");

    cvec.into_iter()
        .unzip::<usize, usize, Vec<usize>, Vec<usize>>().0
        .iter()
        .take(3)
        .product()    
}


pub fn parse_input(input: &str) -> Vec<usize> {
    input
        .lines()
        .map(|line| line.parse::<usize>().unwrap())
        .collect()
}
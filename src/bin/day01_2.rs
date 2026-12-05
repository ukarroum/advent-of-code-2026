use counter::Counter;
use std::io;

fn main() {
    let counter = io::stdin().lines().map(|line| line.unwrap().trim().parse::<i64>().unwrap()).collect::<Counter<_>>();

    let mut res = counter.most_common_ordered();

    res.reverse();

    println!("{}", res[0].0 * res[1].0 * res[2].0);
}

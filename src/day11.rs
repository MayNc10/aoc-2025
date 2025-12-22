use std::{collections::HashMap, usize};

pub fn rpl_dfs(conns: &Vec<Vec<usize>>, dev: usize, out: usize, pmap: &mut HashMap<usize, usize>) -> usize {
    if dev == out { return 1; }
    if dev >= conns.len() { return 0; }
    if let Some(p) = pmap.get(&dev) {
        return *p
    }
    let p = conns[dev].iter()
        .map(|d| rpl_dfs(conns, *d, out, pmap))
        .reduce(|acc, n| acc + n)
        .unwrap();
    pmap.insert(dev, p);
    p
} 

const TEST_INPUT: &str =
"aaa: you hhh
you: bbb ccc
bbb: ddd eee
ccc: ddd eee fff
ddd: ggg
eee: out
fff: out
ggg: out
hhh: ccc fff iii
iii: out";

const TEST_INPUT_SVR: &str = 
"svr: aaa bbb
aaa: fft
fft: ccc
bbb: tty
tty: ccc
ccc: ddd eee
ddd: hub
hub: fff
eee: dac
dac: fff
fff: ggg hhh
ggg: out
hhh: out
you: ";

const INPUT: &str = include_str!("../input/day11.txt");

pub fn day11() {
    let input = INPUT;

    let mut map = input.split("\n")
        .enumerate()
        .map(|(idx, s)| (s.split(":").next().unwrap(), idx))
        .collect::<HashMap<&str, usize>>();
    let out = map.keys().len();
    let you = map["you"];
    let svr = map["svr"];
    let dac = map["dac"];
    let fft = map["fft"];
    map.insert("out", out);
    let conns = input.split("\n")
        .map(|s| s.split(":")
            .skip(1)
            .next().unwrap()
            .split_ascii_whitespace()
            .map(|name| map[name])
            .collect::<Vec<usize>>()
        ).collect::<Vec<Vec<usize>>>();

    let p1 = rpl_dfs(&conns, you, out, &mut HashMap::new());

    println!("p1: {}, p2: {}", p1, 
        rpl_dfs(&conns, svr, fft, &mut HashMap::new()) 
            * rpl_dfs(&conns, fft, dac, &mut HashMap::new()) 
            * rpl_dfs(&conns, dac, out, &mut HashMap::new())
        + rpl_dfs(&conns, svr, dac, &mut HashMap::new()) 
            * rpl_dfs(&conns, dac, fft, &mut HashMap::new()) 
            * rpl_dfs(&conns, fft, out, &mut HashMap::new())
    );

}


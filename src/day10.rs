use std::collections::HashSet;

use microlp::Problem;


pub fn fewest_presses(lights: Vec<u32>, buttons: Vec<HashSet<usize>>) -> u32 {
    let mut problem = Problem::new(microlp::OptimizationDirection::Minimize);
    let vars = (0..buttons.len())
        .map(|_| problem.add_binary_var(1.0)).collect::<Vec<_>>();
    let mut slacks = Vec::new();
    lights.iter()
        .enumerate()
        .for_each(|(idx, light)| {
            let slack = problem.add_integer_var(0.0, (i32::MIN, i32::MAX));
            slacks.push(slack);
            let v = vars.iter()
                .enumerate()
                .filter(|(bidx, _)| buttons[*bidx].contains(&idx))
                .map(|(_, v)| (*v, 1.0f64))
                .chain([(*slacks.last().unwrap(), 2.0)].into_iter());

            problem.add_constraint(v, microlp::ComparisonOp::Eq, *light as f64);
        });
    
    let solution = problem.solve().unwrap();
    
    let f_sum = solution.objective();
    f_sum.round() as u32
}

pub fn lp_joltage(joltage: Vec<u32>, buttons: Vec<HashSet<usize>>) -> u32 {
    // this is a linear programming problem
    // our goal is to determine a vector of counts of button presses
    // in order to minimize the total number of presses
    // and subject to the constraint that the sum of the button presses must equal the joltage values
    let mut problem = Problem::new(microlp::OptimizationDirection::Minimize);
    let vars = (0..buttons.len())
        .map(|_| problem.add_integer_var(1.0, (0, i32::MAX))).collect::<Vec<_>>();

    joltage.iter()
        .enumerate()
        .for_each(|(idx, bound)| {
            let v = vars.iter()
                .enumerate()
                .filter(|(bidx, _)| buttons[*bidx].contains(&idx))
                .map(|(_, v)| (*v, 1.0f64));

            problem.add_constraint(v, microlp::ComparisonOp::Eq, *bound as f64);
        });

    let solution = problem.solve().unwrap();
    
    let f_sum = solution.objective();
    f_sum.round() as u32
}

const TEST_INPUT: &str = 
"[.##.] (3) (1,3) (2) (2,3) (0,2) (0,1) {3,5,4,7}
[...#.] (0,2,3,4) (2,3) (0,4) (0,1,2) (1,2,3,4) {7,5,12,7,2}
[.###.#] (0,1,2,3,4) (0,3,4) (0,1,2,4,5) (1,2) {10,11,11,5,10,5}";

const INPUT: &str = include_str!("../input/day10.txt");

pub fn day10() {
    let input = INPUT;
    let mut p1_presses = 0;
    let mut p2_presses = 0;
    let total = input.split("\n").count();
    for (n, line) in input.split("\n").enumerate() {
        let mut elems = line.split_ascii_whitespace().peekable();
        let light_cfg = {
            let l = elems.next().unwrap();
            &l[1..l.len() - 1]
        };
        let mut lights = Vec::new();
        for c in light_cfg.chars() {
            lights.push(if c == '#' {1} else {0});
        }
        let mut buttons = Vec::new();
        let mut buttons_jolt = Vec::new();
        while elems.peek().unwrap().chars().next().unwrap() != '{' {
            let cfg = elems.next().unwrap();
            let toggle_s = &cfg[1..cfg.len()-1];
            let mut button = HashSet::new();
            let mut jolt_idxs = HashSet::new();
            for idx in toggle_s.split(",").map(|s| s.parse::<u64>().unwrap()) {
                button.insert(idx as usize);
                jolt_idxs.insert(idx as usize);
            }
            buttons.push(button);
            buttons_jolt.push(jolt_idxs);
        }
        let mut joltage = Vec::new();
        let jolt_cfg = elems.next().unwrap();
        let val_s = &jolt_cfg[1..jolt_cfg.len() - 1];
        for v in val_s.split(",").map(|s| s.parse::<u32>().unwrap()) {
            joltage.push(v);
        }
        //println!("joltage: {:?}, buttons: {:?}", joltage, buttons_jolt);
        let p1_v =  fewest_presses(lights, buttons);
        //println!("p1 done!");
        let p2_v =  lp_joltage(joltage, buttons_jolt);
        //println!("p1: {}, p2: {}, {}/{}", p1_v, p2_v, n + 1, total);
        p1_presses += p1_v;
        p2_presses += p2_v;
    }
    println!("p1: {p1_presses}, p2: {p2_presses}");
}
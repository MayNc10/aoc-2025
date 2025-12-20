fn process(idx: usize, map: &Vec<Vec<bool>>, nums: Vec<u64>) -> (Vec<u64>, u64) {
    let new_nums = nums.iter()
        .enumerate()
        .map(|(i, n)| 
        {
            if !map[idx][i] { *n } else { 0 }
        } + {
            if i > 0 && map[idx][i-1] {
                nums[i-1]   
            } else { 0 }
        } + {
            if i < map[idx].len() - 1 && map[idx][i+1] {
                nums[i+1]   
            } else { 0 }
        })
        .collect::<Vec<u64>>();
    let splits = map[idx].iter()
        .enumerate()
        .filter(|(i, b)| **b && nums[*i as usize] > 0)
        .count() as u64;
    (new_nums, splits)
}

pub fn recurse(idx: usize, map: &Vec<Vec<bool>>) -> (Vec<u64>, u64) {
    if idx == 0 {
        let nums = MAP
            .split_ascii_whitespace()
            .next().unwrap()
            .chars().map(|c| if c == 'S' {1} else {0})
            .collect::<Vec<u64>>();
        process(idx, map, nums)
    } else {
        let (nums, splits) = recurse(idx - 1, map);
        let (new_nums, s) = process(idx, map, nums);
        (new_nums, splits + s)
    }
}

pub fn day7() {
    // parse map
    let map = MAP.split_ascii_whitespace().map(|l| {
        l.chars().map(|c| c == '^')
        .collect::<Vec<bool>>()    
    }).collect::<Vec<Vec<bool>>>();
    
    let (nums, splits) = recurse(map.len() - 1, &map);
    
    let p1 = splits;
    let p2 = nums.into_iter().reduce(|acc, n| acc + n).unwrap_or(0);
    println!("p1: {p1}, p2: {p2}");
}

const TEST_MAP: &str = 
".......S.......
...............
.......^.......
...............
......^.^......
...............
.....^.^.^.....
...............
....^.^...^....
...............
...^.^...^.^...
...............
..^...^.....^..
...............
.^.^.^.^.^...^.
...............";

const MAP: &str = include_str!("../input/day7.txt");
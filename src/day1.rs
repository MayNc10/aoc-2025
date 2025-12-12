pub fn day1p1(input: &str) {
    let mut c = 50;
    let mut ans = 0;
    for line in input.split_ascii_whitespace() {
        let val = line[1..].parse::<i32>().unwrap() * (if &line[0..1] == "L" { -1 } else { 1 });
        c += val;
        c %= 100;
        if c == 0 { ans += 1; }
    }
    println!("{ans}");
}

pub fn day1p2(input: &str) {
    let mut c: u32 = 50;
    let mut ans = 0;
    for line in input.split_ascii_whitespace() {
        let prev_c = c;
        let mut val = line[1..].parse::<u32>().unwrap();
        ans += val / 100;
        val %= 100;
        let left = &line[0..1] == "L" ;
        if left { c += 100 - val } else { c += val }
        c %= 100;
        //println!("c: {c}, prev_c: {prev_c}, left: {left}");
        if c == 0 || (left && prev_c != 0 && c > prev_c) || (!left && prev_c != 0 && prev_c > c ) { ans += 1; }
    }
    println!("{ans}");
}
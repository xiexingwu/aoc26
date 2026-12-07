use std::{collections::HashMap, fs::File, io::Read};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    {
        let mut file = File::open("d1_input1.md")?;
        let mut contents = String::new();
        file.read_to_string(&mut contents)?;
        println!("d1: {:?}", d1(contents));
    }
    {
        let mut file = File::open("d2_input1.md")?;
        let mut contents = String::new();
        file.read_to_string(&mut contents)?;
        _ = contents.pop(); // EOF \n
        println!("d2: {:?}", d2(&contents));
        println!("d2_p2: {:?}", d2_p2(&contents));
    }
    return Ok(());
}

/// Returns answer as (part1, part2)
fn d1(input: String) -> (u32, u32) {
    let mut map = HashMap::new();
    for id in input.split_whitespace() {
        let id = id.parse::<u32>().unwrap();
        let count = map.entry(id).or_insert(0);
        *count += 1;
    }
    let mut count: Vec<_> = map.iter().collect();
    count.sort_by(|a, b| b.1.cmp(a.1));
    return (
        count[0..3]
            .iter()
            .map(|m| *m.0)
            .reduce(|acc, e| acc * e)
            .unwrap(),
        count[count.len() - 3..count.len()]
            .iter()
            .map(|m| *m.0)
            .reduce(|acc, e| acc * e)
            .unwrap(),
    );
}

const RULER: &str = "roygbv";
fn d2(input: &String) -> u32 {
    let mut cur = 'r';
    let mut dist = 0;
    for next in input.chars() {
        let t = RULER.find(next).unwrap();
        let p = RULER.find(cur).unwrap();
        cur = next;

        if t == p {
            dist += 6;
        } else {
            dist += ((t as isize) - (p as isize)).rem_euclid(RULER.len() as isize);
        }
    }
    return dist as u32;
}

fn d2_p2(input: &String) -> u32 {
    let mut modified = Vec::from(input.clone());
    modified.sort_by(|a, b| {
        if *a == b'r' {
            std::cmp::Ordering::Less
        } else {
            RULER
                .find(*b as char)
                .unwrap()
                .cmp(&RULER.find(*a as char).unwrap())
        }
    });
    println!("{}", String::from_utf8(modified.clone()).unwrap());
    let dist = d2(&String::from_utf8(modified).unwrap());
    return dist;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_d1() {
        let contents = "57
                        57
                        55
                        57
                        76
                        78
                        57
                        45
                        43
                        78
                        43
                        76
                        43
                        78
                        57
                        45
                        57
                        76
                        43
                        43
                        76";

        assert_eq!((186276, 193050), d1(String::from(contents)));
    }

    #[test]
    fn test_d2() {
        assert_eq!(11, d2(&String::from("roygbv")));
        assert_eq!(30, d2(&String::from("vbgyor")));
        assert_eq!(35, d2(&String::from("vvvvvv")));
    }
}

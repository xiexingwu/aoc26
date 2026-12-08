use std::collections::HashMap;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    {
        let contents = std::fs::read_to_string("d1_input1.md")?;
        println!("d1: {:?}", d1(contents));
    }

    {
        let mut contents = std::fs::read_to_string("d2_input1.md")?;
        _ = contents.pop(); // EOF \n
        println!("d2: {:?}", d2(&contents));
        println!("d2_p2: {:?}", d2_p2(&contents));
    }

    {
        let contents = std::fs::read_to_string("d3_input1.md")?;
        println!("d3: {:?}", d3(contents.as_str()));
    }
    Ok(())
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
    (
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
    )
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
            dist += (t + 5 - p) % 6 + 1;
        }
    }
    dist as u32
}

fn d2_p2(input: &String) -> u32 {
    let mut modified = input.clone().into_bytes();
    modified.sort_by_key(|&k| (6 - RULER.find(k as char).unwrap()) % 6);
    d2(&String::from_utf8(modified).unwrap())
}

/// Column indices of trees (`#`) in a row, in ascending order
fn tree_cols(row: &[u8]) -> impl Iterator<Item = usize> + '_ {
    row.iter()
        .enumerate()
        .filter(|&(_, &b)| b == b'#')
        .map(|(col, _)| col)
}

// Returns answers for (part1, part2)
fn d3(input: &str) -> (u32, u32) {
    let mut squares = 0;
    let mut rotated = 0;
    let rows = input.lines().map(str::as_bytes).collect::<Vec<_>>();

    for (row1, row1_locs) in rows[..rows.len().saturating_sub(1)].iter().enumerate() {
        let row1_cols = tree_cols(row1_locs).collect::<Vec<_>>();
        for (i, &col1) in row1_cols.iter().enumerate() {
            // For un-rotated squares, we search the same row
            for &col2 in row1_cols[i + 1..].iter() {
                let dist = col2 - col1;
                let row2 = row1 + dist;
                let Some(&row2_locs) = rows.get(row2) else {
                    break;
                };
                if row2_locs[col1] == b'#' && row2_locs[col2] == b'#' {
                    squares += 1;
                }
            }

            // For rotated-squares, we assume we're left-most tree. We then search top-right
            // quadrant for all trees as candidate top-most trees, compute the row/col move to get
            // there, then try to find right-most and bottom-most trees
            for (row2, row2_locs) in rows[..row1].iter().enumerate() {
                for col2 in tree_cols(row2_locs).skip_while(|&c| c <= col1) {
                    let (dr, dc) = (row1 - row2, col2 - col1);
                    let (row3, col3) = (row2 + dc, col2 + dr);
                    let (row4, col4) = (row1 + dc, col1 + dr);
                    let (Some(&row3_locs), Some(&row4_locs)) = (rows.get(row3), rows.get(row4))
                    else {
                        break;
                    };
                    if row3_locs.get(col3) == Some(&b'#') && row4_locs.get(col4) == Some(&b'#') {
                        rotated += 1;
                    }
                }
            }
        }
    }
    (squares, squares + rotated)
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
        assert_eq!(30, d2(&String::from("vbgyor")));
        assert_eq!(11, d2(&String::from("roygbv")));
        assert_eq!(35, d2(&String::from("vvvvvv")));
    }

    #[test]
    fn test_d2_p2() {
        assert_eq!(33, d2_p2(&String::from("vrvbvg")));
        assert_eq!(55, d2_p2(&String::from("groovyyoyo")));
        assert_eq!(103, d2_p2(&String::from("roygbvroygbvroygbv")));
    }

    #[test]
    fn test_d3() {
        assert_eq!(
            (5, 6),
            d3("#..#..#
.......
.......
#..#..#
.......
.......
#..#..#")
        );
        assert_eq!(
            (0, 6),
            d3("..#....
....#..
.#....#
...#...
#....#.
..#....
....#..")
        );
    }
}

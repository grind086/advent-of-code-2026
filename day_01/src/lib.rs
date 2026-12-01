use std::collections::HashMap;

use anyhow::Result;

pub fn part_1(input: &str) -> Result<u32> {
    let ids = parse_input(input)?;
    let occ = count_occurrences(&ids);
    let out = occ.iter().take(3).fold(1, |acc, (id, _)| *id * acc);
    Ok(out)
}

pub fn part_2(input: &str) -> Result<u32> {
    let ids = parse_input(input)?;
    let occ = count_occurrences(&ids);
    let out = occ.iter().rev().take(3).fold(1, |acc, (id, _)| *id * acc);
    Ok(out)
}

fn parse_input(input: &str) -> Result<Vec<u32>> {
    input
        .split('\n')
        .filter(|s| !s.is_empty())
        .map(str::parse)
        .collect::<Result<_, _>>()
        .map_err(Into::into)
}

fn count_occurrences(input: &[u32]) -> Vec<(u32, usize)> {
    let mut map = HashMap::<_, usize>::with_capacity(input.len());
    input.iter().for_each(|n| *map.entry(*n).or_default() += 1);

    let mut vec = map.into_iter().collect::<Vec<_>>();
    vec.sort_by(|a, b| b.1.cmp(&a.1).then(b.0.cmp(&a.0)));
    vec
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_input_str() {
        assert_eq!(parse_input("1\n2\n3").unwrap(), vec![1, 2, 3]);
    }

    #[test]
    fn count() {
        let occ = count_occurrences(&[1, 1, 2, 6, 3, 2, 1]);
        assert_eq!(occ, vec![(1, 3), (2, 2), (6, 1), (3, 1)])
    }
}

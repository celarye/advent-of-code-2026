use std::collections::HashMap;

advent_of_code::solution!(1);

pub fn part_one(input: &str) -> Option<u64> {
    // Version 1:
    //let mut biggest_three = [0, 0, 0];
    //let mut occurrences = HashMap::new();

    //let ids = input.split("\n");

    //for id in ids {
    //    let id = id.parse::<u64>().unwrap_or(0);

    //    let occurrence = *occurrences.entry(id).and_modify(|e| *e += 1).or_insert(1);

    //    if biggest_three.contains(&id) {
    //        continue;
    //    }

    //    for biggest_three_entry in biggest_three.iter_mut() {
    //        if occurrence > *occurrences.get(biggest_three_entry).unwrap_or(&0) {
    //            *biggest_three_entry = id;

    //            break;
    //        }
    //    }
    //}

    //Some(biggest_three[0] * biggest_three[1] * biggest_three[2])

    // Version 2:
    //let mut occurrences = HashMap::new();

    //occurrences.insert(0, 0);

    //for id in input.split("\n") {
    //    *occurrences
    //        .entry(id.parse::<u64>().unwrap_or(0))
    //        .or_default() += 1;
    //}

    //let mut occurrences = occurrences
    //    .into_iter()
    //    .map(|(k, v)| (v, k))
    //    .collect::<Vec<_>>();

    //occurrences.sort();

    //Some(occurrences.into_iter().rev().take(3).map(|o| o.1).product())

    // Version 3;
    let mut biggest_three = [(0, 0), (0, 0), (0, 0)];
    let mut occurrences = HashMap::new();

    occurrences.insert(0, 0);

    for id in input.split("\n") {
        *occurrences
            .entry(id.parse::<u64>().unwrap_or(0))
            .or_default() += 1;
    }

    for (id, occurrence) in occurrences.into_iter() {
        let mut smallest_of_three = None;

        for (index, biggest_three_entry) in biggest_three.iter_mut().enumerate() {
            if occurrence > biggest_three_entry.0
                && smallest_of_three.unwrap_or((u8::MAX, 0)).0 >= biggest_three_entry.0
            {
                smallest_of_three = Some((biggest_three_entry.0, index));
            }
        }

        if let Some(smallest_of_three) = smallest_of_three {
            biggest_three[smallest_of_three.1] = (occurrence, id);
        }
    }

    Some(biggest_three[0].1 * biggest_three[1].1 * biggest_three[2].1)
}

pub fn part_two(input: &str) -> Option<u64> {
    // Version 1:
    let mut smallest_three = [(u8::MAX, 0), (u8::MAX, 0), (u8::MAX, 0)];
    let mut occurrences = HashMap::new();

    occurrences.insert(0, u8::MAX - 1);

    let ids = input.split("\n");

    for id in ids {
        let id = id.parse::<u64>().unwrap_or(0);

        occurrences.entry(id).and_modify(|e| *e += 1).or_insert(1);
    }

    for (id, occurrence) in occurrences.into_iter() {
        for smallest_three_entry in smallest_three.iter_mut().rev() {
            if occurrence < smallest_three_entry.0 {
                *smallest_three_entry = (occurrence, id);
                smallest_three.sort();

                break;
            }
        }
    }

    Some(smallest_three[0].1 * smallest_three[1].1 * smallest_three[2].1)

    // Version 2:
    //let mut occurrences = HashMap::new();

    //occurrences.insert(0, u8::MAX - 1);

    //for id in input.split("\n") {
    //    let id = id.parse::<u64>().unwrap_or(0);

    //    *occurrences.entry(id).or_default() += 1;
    //}

    //let mut occurrences = occurrences
    //    .into_iter()
    //    .map(|(k, v)| (v, k))
    //    .collect::<Vec<_>>();

    //occurrences.sort();

    //Some(occurrences.into_iter().take(3).map(|o| o.1).product())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(193050));
    }
}

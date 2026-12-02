advent_of_code::solution!(2);

pub fn part_one(input: &str) -> Option<u64> {
    let mut count = 0;
    let mut last_point = 0;

    for point in input.chars() {
        let new_point = match point {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => return Some(count),
        };

        if last_point < new_point {
            count += new_point - last_point;
        } else {
            count += 6 - last_point + new_point;
        }

        last_point = new_point;
    }

    Some(count)
}

pub fn part_two(input: &str) -> Option<u64> {
    // Version 1:
    let mut input = input.chars().collect::<Vec<_>>();

    input.sort_by(|a, b| {
        let a = match a {
            'r' => 0,
            'o' => 5,
            'y' => 4,
            'g' => 3,
            'b' => 2,
            'v' => 1,
            _ => 6,
        };
        let b = match b {
            'r' => 0,
            'o' => 5,
            'y' => 4,
            'g' => 3,
            'b' => 2,
            'v' => 1,
            _ => 6,
        };

        a.cmp(&b)
    });

    part_one(&input.iter().collect::<String>())

    // Version 2 (broken):
    //let mut count = 0;
    //let mut last_point = 0;

    //let mut o = false;
    //let mut y = false;
    //let mut g = false;
    //let mut b = false;
    //let mut v = false;

    //println!("roygbv");
    //println!("{input}");

    //for point in input.chars() {
    //    print!("{point}: ");

    //    count += match point {
    //        'r' => helper(&mut true, 0, &mut 0),
    //        'o' => helper(&mut o, 1, &mut last_point),
    //        'y' => helper(&mut y, 2, &mut last_point),
    //        'g' => helper(&mut g, 3, &mut last_point),
    //        'b' => helper(&mut b, 4, &mut last_point),
    //        'v' => helper(&mut v, 5, &mut last_point),
    //        _ => return Some(count),
    //    };
    //}

    //Some(count)
}

//fn helper(id: &mut bool, index: u64, last_point: &mut u64) -> u64 {
//    if !*id {
//        let count = if *last_point < index {
//            println!("\nHIT");
//            println!("{index} - {last_point}");
//            index - *last_point
//        } else {
//            6 - *last_point + 1
//        };
//
//        *id = true;
//
//        *last_point = index;
//
//        println!("{}", count);
//
//        count
//    } else {
//        *last_point = index;
//
//        println!("{}", 6);
//
//        6
//    }
//}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 1,
        ));
        assert_eq!(result, Some(16));

        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 2,
        ));
        assert_eq!(result, Some(11));

        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 3,
        ));
        assert_eq!(result, Some(30));

        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 4,
        ));
        assert_eq!(result, Some(35));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 5,
        ));
        assert_eq!(result, Some(32));

        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 6,
        ));
        assert_eq!(result, Some(33));

        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 7,
        ));
        assert_eq!(result, Some(55));

        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 8,
        ));
        assert_eq!(result, Some(103));
    }
}

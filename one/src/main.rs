use std::convert::TryInto;
use std::fs;

/// Part 1
fn calc_fuel(module: u32) -> Option<u32> {
    let module: f32 = ((module / 3) as f32).floor();
    let module: i32 = (module as i32) - 2;
    match module.try_into() {
        Ok(v) => Some(v),
        Err(_) => None
    }
}

/// Part 2
fn calc_total_fuel(mut module: u32) -> u32 {
    let mut total = 0;
    loop {
        if let Some(fuel) = calc_fuel(module) {
            total += fuel;
            module = fuel;
        } else {
            break
        }
    }

    total
}

fn main() {
    let input = fs::read_to_string("input.txt").unwrap();
    let modules: Vec<u32> = input.lines().map(|s| s.parse().unwrap()).collect();
    let mut total = 0;

    for module in modules {
        total += calc_total_fuel(module);
    }

    println!("Total: {}", total)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_calc_fuel() {
        assert_eq!(calc_fuel(12).unwrap(), 2);
        assert_eq!(calc_fuel(14).unwrap(), 2);
        assert_eq!(calc_fuel(1969).unwrap(), 654);
        assert_eq!(calc_fuel(100756).unwrap(), 33583);
        assert_eq!(calc_fuel(2).is_none(), true)
    }

    #[test]
    fn test_calc_total_fuel() {
        assert_eq!(calc_total_fuel(1969), 966);
        assert_eq!(calc_total_fuel(100756), 50346);
    }
}

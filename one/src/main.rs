use std::fs;

fn calc_fuel(module: &str) -> u32 {
    let module: u32 = module.parse().unwrap();
    let module: f32 = ((module / 3) as f32).floor();
    (module as u32) - 2
}

fn main() {
    let mut total = 0;
    for module in fs::read_to_string("input.txt").unwrap().lines() {
        total += calc_fuel(module);
    }

    println!("Total: {}", total)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_calc_fuel() {
        assert_eq!(calc_fuel("12"), 2);
        assert_eq!(calc_fuel("14"), 2);
        assert_eq!(calc_fuel("1969"), 654);
        assert_eq!(calc_fuel("100756"), 33583);
    }
}

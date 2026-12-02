fn main() -> color_eyre::Result<()> {
    let input = std::fs::read_to_string("inputs/day1")?;

    let mut freq = std::collections::HashMap::new();
    for line in input.lines() {
        let n = line.parse::<u32>()?;
        freq.entry(n).and_modify(|e| *e += 1).or_insert(1u32);
    }
    let mut sorted = freq.iter().collect::<Vec<_>>();
    sorted.sort_by_key(|n| n.1);
    // for (n, v) in sorted.iter().rev().take(3) {
    //     println!("{n}, {v}");
    // }
    let product = sorted.iter().rev().take(3).map(|n| n.0).product::<u32>();
    println!("{product}");

    // for (n, v) in sorted.iter().take(3) {
    //     println!("{n}, {v}");
    // }
    let product = sorted.iter().take(3).map(|n| n.0).product::<u32>();
    println!("{product}");

    Ok(())
}

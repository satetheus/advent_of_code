# Advent_of_Code
My [Advent of Code](https://adventofcode.com/) solutions.

## Dependencies:
- rust/cargo
- direnv
- nix-direnv
- my fork of [nix-dev-tempates](https://github.com/satetheus/nix-dev-templates/)

## Installation:
Clone the repo & `cd` into it.

## Running:
For any given day, `cd` into the directory for the year of the solution. Then you can run:
```bash
cargo run --bin day_{whichever day you want}
```
or you can build all the days like this:
```bash
cargo build -r
```
& run them like this:
```bash
./target/release/day_{whichever day you want}
```

# aoc2026
Advent of code 2026 (rust)


Helper libraries:

**bench**
Provides function benchmarking, used by **aoc** library

Usage:

    cargo run --release bench=100

This will run solver for default input 100 times to calculate total and average time

    cargo run --release bench=100 input=input_puzzle2.txt

This will run solver for specified input data 100 times to calculate total and average time


**aoc**
Provides `main` and `auto_test` functions

    fn main

This function helps you automate execution mode (single input or bench mode)

    fn auto_test

This function finds all `input_test*` files and runs them and compares output to respective `ouput_test*` files


**dayX**

For each day copy this simple template and implement solver method (and update Cargo.toml)

This will automatically let you use:

A. Run solver against input_puzzle1.txt which is expected default input

    cargo run --release

B. Run solver against input_puzzle1.txt which is expected default input

    cargo run --release input=input_puzzle2.txt

C. Run benchmarking feature for specific input

    cargo run --release input=input_puzzle1.txt bench=100

D. run all available tests

    cargo test -- --nocapture


## Performance

Testing on regular M5 MacBook Pro.

|Day |Puzzle    | Average time | Comment                                                                 |
|----|----------|--------------|-------------------------------------------------------------------------|
|Day1|Puzzle1   |  0.082 ms    | Easy                                                                    |
|Day1|Puzzle2   |  0.072 ms    | Even easier                                                             |
|Day2|Puzzle1   |  0.050 ms    | Understanding the task took the most time                               |
|Day2|Puzzle2   |  0.070 ms    | Nice twist.                                                             |
|Day3|Puzzle1   |  0.210 ms    | Pretty simple.                        		                             |
|Day3|Puzzle2   |  5.210 ms    | Tried to solve it in a too "correct way". no cos required thiss time    |
|Day4|Puzzle1   |  0.242 ms    | Obvious, but need a smart algo to work efficiently. 	                 |
|Day4|Puzzle2   |  0.912 ms    | No catch.                                                               |
|Day5|Puzzle1   |  0.055 ms    | Nice and efficient, especially using Rust types 	                     |
|Day5|Puzzle2   |  1.364 ms    | Need to see what not to check to avoid stack overflow                   |
|Day5|Puzzle2.2 |  1.299 ms    | Bonus implementation using queue approach to drop recurssion            |
|Day6|Puzzle1   | 15.686 ms    | BFS + path backtracking				                                 |
|Day6|Puzzle2   | 24.303 ms    | BFS + multivariable equation solution + rotations                       |
|Day7|Puzzle1   |  0.236 ms    | Dependency graph and traversal         				                 |
|Day7|Puzzle2   |  3.484 ms    | Linear algebra. Using Gausian-Jorgan elimination.                       |
|Day8|Puzzle1   |  0.034 ms    | One of the easiest so far        				                         |
|Day8|Puzzle2   |  70.40 ms    | Finding patterns. Probably could be more optimal                        |



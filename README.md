# From Python to Rust, Volume 2: Collections and Iteration

The programs for Volume 2 of the cookbook *From Python to Rust*. Each of the 96 recipes has a folder with two complete programs, one in Rust and one in Python, that do the same job.

## The book

The recipes, with their explanations, are in *From Python to Rust, Volume 2: Collections and Iteration*, on Kindle: <https://www.amazon.com/dp/B0HV76PCLM>

It follows Volume 1: Values and Text (book: <https://www.amazon.com/dp/B0HWTDS8V9>, code: <https://github.com/RustBase/From-Python-To-Rust-Volume-1>). Volumes 3 (Classes and Projects) and 4 (The Outside World and Advanced Rust) are out on 2 February 2027.

## What you need

- Rust 1.99 or later (2024 edition), from <https://rustup.rs>
- Python 3.12 or later

## Run a recipe

The whole volume is one Cargo project. Run the Rust program of a recipe from this folder by its number. Recipe 11.4 is `r11-04`:

```
cargo run --bin r11-04
```

The Python program is in the same recipe folder as `main.rs`. Run it with `python` (`py` on Windows) and the path of the `.py` file.

The first build downloads two crates: `itertools` for recipes 16.9 and 16.10 and `indexmap` for recipe 18.8, with the crates they depend on. The other recipes use only the standard library.

## Chapters

| Chapter | Title | Recipes |
|---|---|---|
| 11 | [Lists and Vectors](11-lists-vec) | 14 |
| 12 | [Advanced Loops and Pattern Matching](12-loops-in-depth) | 9 |
| 13 | [Advanced Functions](13-functions-in-depth) | 8 |
| 14 | [Error Handling](14-errors-and-exceptions) | 11 |
| 15 | [Iterators and Comprehensions](15-iterators-and-comprehensions) | 12 |
| 16 | [The Iterator Toolkit](16-the-iterator-toolkit) | 11 |
| 17 | [Sorting and Searching](17-sorting-and-searching) | 8 |
| 18 | [Dictionaries and Hash Maps](18-dictionaries-hashmap) | 14 |
| 19 | [Sets and Other Collections](19-sets) | 9 |

## How the programs relate to the book

Comments such as `Code 11.4.2` give the label of the snippet in the book. Where a recipe has several snippets, one program holds them all. Some Rust programs also contain assertions that check claims made in the recipe; they print nothing when they pass.

Four recipes stop with an error on purpose, because that is what they teach: 13.8 and 14.7 end with exit code 2, and 14.9 and 14.10 end with a panic in Rust and a traceback in Python.

## Corrections

This repository holds the code as printed in the book, and it doesn't take pull requests. If something is wrong, please write to Hello@ToRust.in.

## License

The code is released under the MIT license. See [LICENSE](LICENSE).

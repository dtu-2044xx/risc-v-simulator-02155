> All `cargo` commands must be executed in the root of our repository

# Building and running the simulator

Our simulator is written in [Rust](https://www.rust-lang.org/). We have developed and tested our simulator on:

- A WSL Docker development container running Debian Bookworm with `rustc` version 1.82.0.
- A WSL Docker development container running Ubuntu 24.04 with `rustc` version 1.83.0.
- MacOS 14.6.1 (Sonoma) with `rustc` version 1.83.0.

To build our application:

`cargo build --release`

The output is in `./target/release/`, where the executable will have the name `risc-v-sim`.

To run our application:

`risc-v-sim <path-to-.bin-file>`

The simulator will execute the given `.bin` file and print the register values in the console and do a binary dump to a file called `output.res`, which is located in the directory that the simulator was executed from.

# Running our automated tests

Our automated tests can be executed with:

`cargo test`

This goes though every `.bin` in the task1, 2, 3 and 4 folders and compares our output with the expected output automatically.

## Utilities

- Vector of u8 to a u32 converter.
- u32 to vector of u8 converter.

# Design

## Flowchart

```mermaid
flowchart TD

s((Start))
--> inputcheck1(Was 1, and only 1 argument given?) -- No --> e((End))
inputcheck1 -- Yes --> inputcheck2(Is the argument a valid file path?) -- No --> e
inputcheck2 -- Yes --> readIns(Read file as byte array)
--> combineIns(Combine four bytes to a word, an instruction)
--> read(Read an instruction) --> opcode(Decode opcode)
--> isType1(Is instruction = LUI, AUIPC, JAL, JALR, PAUSE or ECALL?)
-- Yes --> decode(Decode instruction) --> execute(Execute instruction)
isType1 -- No --> f(Decode instruction) --> isType2(Match func3. Is instruction = SRLI, SRAI, ADD, SUB, SRL or SRA?) -- Yes --> func7(Match func7) --> execute
isType2 -- No --> execute
execute --> more(Are there more instruction left?) -- Yes --> combineIns
more -- No --> print(Dump registers to file) --> e
execute -- ecall 10 --> print
```

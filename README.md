# Design

## Memory

### Proposal 1

A mapping from an address to a Data object. The data object contains both the value, that should be stored on the address, and how many bytes the data takes up.
The memory struct has a size and is updated accordingly when something is added to the memory, so that the memory limit is enforced.

### Proposal 2

Just use a vector. Each element is u8 and `LW` reads 4 elements from the given address and combines them to a u32. `SW` receives a u32, converts it to a u8 vector and writes to the array starting from the given address.

An address to index converter is needed.

Remember to choose endian type.

## Registers

### Proposal 1

A register enum that has all of the names, they are mapped .

A register struct contains a name, that is an enum, and a values.

The main simulator has a vector of registers structs.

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

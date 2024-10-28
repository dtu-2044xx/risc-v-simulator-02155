# Design

## Memory

### Proposal 1

A mapping from an address to a Data object. The data object contains both the value, that should be stored on the address, and how many bytes the data takes up.
The memory struct has a size and is updated accordingly when something is added to the memory, so that the memory limit is enforced.

## Registers

### Proposal 1

A register enum that has all of the names, they are mapped .

A register struct contains a name, that is an enum, and a values.

The main simulator has a vector of registers structs.

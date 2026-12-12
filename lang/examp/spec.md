[Atom type] 0x0 till 0x3
[Atom length] 0x4 till 0x7

Types (vtyp):
0x00: u8;
0x01: u16;
0x02: u32;
0x03: u64;
0x04: i8;
0x05: i16;
0x06: i32;
0x07: i64;
0x08: f32;
0x09: f64;
0x0A: bool;
0x0B: string;
0x0C: list(vtyp);
0x18: user-types (structs, enums, etc.)

FUNC Load proc:
1. Load immediates into linear mem from 0x00 till N
2. Load setup regs into R0 till R15
3. Run code

FUNC Bytecode:
0h is start of instruction closest to start of file.
3h is closest to end.
```
0h                1h                   2h                3h
+--------+--------+-----------+--------+-----------------+------------------+
| b (4b) | c (4b) | dest (4b) | a (4b) | opcode_low (8b) | opcode_high (8b) |
+--------+--------+-----------+--------+-----------------+------------------+
```

"INDX"
str author,
str title,
str desc,
str win_title,
str win_favicon,
varint app_comp

"STUC"
varint id (from 0x18: user-types),
vtyp entries[]

"FUNC"
varint id,
str immediates,
str bytecode

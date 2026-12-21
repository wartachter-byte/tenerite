# Tenerite | v0.1 | Core.md
To make a valid implentation of a Tenerite VM, you must comply with this specification. <br>
This spec uses different math syntax which might be incompatible with normal math syntax, please reference the [math document](/docs/v0.1/math.md) if the meaning is unclear.

# 1. Types
## 1.1 State
### 1.1.1. **Unsigned Integers**
```math
\begin {gathered}
\text{u} N (S) \in S \\
S = 0 \mid 1 \mid 2 \mid .. \mid 2 ^ {N} - 1
\end {gathered}
```
### 1.1.2. **Signed Integers**
```math
\begin {gathered}
\text{i} N (S) \in S \\
S = -(2 ^ {N - 1}) \mid ... \mid -1 \mid 0 \mid 1 \mid ... \mid 2 ^ {N - 1} - 1
\end {gathered}
```
### 1.1.3. **Floats**
```math
\begin{gathered}
\text{f32} (S, M, E) \in
\begin{cases}
S \times \dfrac{M} {2 ^ {23}} \times 2 ^ E & \text{if } 1 \le E \le 254 \\
S \times (M - 2 ^ {23}) \times 2 ^ E & \text{if }
\end{cases} \\
S = -1 \mid 1 \\
M = 2 ^ {23} \mid 2 ^ {23} + 1 \mid ... \mid 2 ^ {24} - 1 \\
E = 0 \mid 1 \mid 2 \mid ... \mid 255
\end{gathered}
```
## State

### Linear memory
```python (plain-spec)
# plain-spec (like python 3.12)
# module: 'linear_memory'

import types from local

class LinearMemory:
    val: dict
    # All values are of type u8 and all keys int
    MUST all((isinstance(item.value, u8) and isinstance(item.key, int)) for item in val)

    def grow(self, size: int):
        # Repeat size times
        for _ in range(size):
            self.val.append(0)
    
    def shrink(self, size: int) -> bool:
        # Can't pop stuff that doesn't exist
        if len(self.val) < size:
            return False
        
        # Repeat size times
        for _ in range(size):
            self.val.pop()
        
        return True
    
    def can_acces(self, index: int) -> bool:
        # Negative
        if index < 0:
            return False
        # Outside the length
        if index >= len(self.val):
            return False
        
        return True
```

### Stack
```python (plain-spec)
# plain-spec (like python 3.12)
# module: 'stack'

import types from local

class Stack:
    val: list
    # All values are of type u32 | u64 | i32 | i64 | f32 | f64
    MUST all(isinstance(item, (u32 | u64 | i32 | i64 | f32 | f64)) for item in val)

    def push(self, value: u32 | u64 | i32 | i64 | f32 | f64):
        self.val.append(value)
    
    def pop(self) -> u32 | u64 | i32 | i64 | f32 | f64:
        return self.val.pop()
```

### Code
```python (plain-spec)
# plain-spec (like python 3.12)
# module: 'code'

import types from local

class Code:
    val: list
    # All values are of type
```
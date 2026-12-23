# Tenerite | v0.1 | Complete.md
To make a valid implentation of a Tenerite VM, you must comply with this specification.
All note blocks in this document only provide additional clarification, but they can 
contain 
errors. Always reference the equations in case something is ambigious.
This document uses math in the form of KaTeX/LaTeX, please use a program that can render 
these formats as their source form is quite hard to read.

# 1. Types

## 1.1. Sets
This section defines all sets of $`\text{U}_N`$, $`\text{I}_N`$ and $`\text{F}_{N,P}`$ alongside
the aliases $`\text{F}_{32}`$ and $`\text{F}_{64}`$.

### 1.1.1. **Unsigned Integers**
```math
\text{U}_N = \left \{ 0, 1, 2, ... \thinspace , 2 ^ {N} - 1 \right \}
```

### 1.1.2. **Signed Integers**
> [!NOTE]
> The range is equal to that of two's complement
```math
\text{I}_N = \left \{- \left (2 ^ {N - 1} \right ), ... \thinspace , -1, 0, 1, ...
\thinspace , 2 ^ {N - 1} - 1 \right \}
```

### 1.1.3. **Floats**
> [!NOTE]
> This is an implementation of IEEE 754 in math.

> [!IMPORTANT] 
> $`+0`$ and $`-0`$ in $`\text{Spec}`$ are 2 distinct symbols, so $`-0 \neq +0`$.

```math
\begin{gathered}
    \text{Norm}_{N, P} = \left \{ S \times \left (\dfrac{M} {2 ^ N} + 1 \right) 
        \times 2 ^ {E - 2 ^ {P - 1} + 1} \; \middle | \; 
        S \in \left \{-1, 1 \right \}, M \in \text{U}_N \cap \{0\}, E \in 
        \left \{1, ... \thinspace , 2 ^ P - 2 \right \} \right \} \\[1em]
    \text{Sub}_{N, P} = \left \{S \times \dfrac{M} {2 ^ N} 
        \times 2 ^ {- \left (2 ^ {P - 1} - 2 \right )} \; \middle | \; 
        S \in \left \{-1, 1 \right \}, M \in \text{U}_N \right \} \\[0.8em]
    \text{Spec} = \left \{-\infty, +\infty, \text{NaN}, -0, +0 \right \} \\
    \text{F}_{N,P} = \text{Norm}_{N, P} \space \cup \space \text{Sub}_{N, P} 
    \space \cup \space \text{Spec} \\ \\
    \text{F}_{32} = \text{F}_{23, 8} \\
    \text{F}_{64} = \text{F}_{52, 11}
\end{gathered}
```

## 1.2. Conversions
This section defines conversions of elements in $`\text{U}_N, \text{I}_N`$ and $`\text{F}_N`$.
> [!IMPORTANT] 
> **For 1.2.1. Unsigned Integers & 1.2.2. Signed Integers:** \
> "$`\to`$" is part of the function name.

> [!NOTE] 
> **For 1.2.1. Unsigned Integers & 1.2.2. Signed Integers:** \
> Conversion according to two's complement (so it can simply be re-interpreted)

### 1.2.1. Unsigned Integers
in $`\text{F}_N \to \text{U}_{M, r}`$ r is a [roundingMethod](#131-rounding-to-integer)
under 1.3.1. Rounding to integer
```math
\begin{gathered}\\
    \text{I}_N \to \text{U}_M (x) =
    \begin{cases}
        x & x \ge 0 \\
        2 ^ M + x & x \lt 0
    \end{cases} \\ \\
    \text{F}_N \to \text{U}_{M, r}(x) = \text{Usat}_M(r(x)) \\ \\
    \text{Usat}_N(x) =
    \begin{cases}
        0 & \text{if } x \le 0 \lor x \in \{-0, +0, \text{NaN}, -\infty\} \\
        2 ^ N - 1 & \text{if } x \gt 2 ^ N - 1 \lor x = +\infty \\
        x & \text{otherwise}
    \end{cases}
\end{gathered}
```

### 1.2.2. Signed Integers
in $`\text{F}_N \to \text{I}_{M, r}`$ r is a [roundingMethod](#131-rounding-to-integer) 
under 1.3.1. Rounding to integer
```math
\begin{gathered}
    \text{U}_N \to \text{I}_M(\text{x}) =
    \begin{cases}
        \text{x} & \text{if x} \lt 2 ^ {M - 1} \\
        \text{x} - 2 ^ M & \text{if x} \ge 2 ^ {M - 1}
    \end{cases} \\ \\
    \text{F}_N \to \text{I}_{M, r}(x) = \text{Isat}_M(r(x)) \\ \\
    \text{Isat}_N(x) =
    \begin{cases}
        - 2 ^ {N - 1} & \text{if } x \le - 2 ^ {N - 1} \lor x = -\infty \\
        2 ^ {N - 1} - 1 & \text{if } x \gt 2 ^ {N - 1} \lor x = +\infty \\
        0 & \text{if } x \in \{-0, +0, \text{NaN}\} \\
        x & \text{otherwise} 
    \end{cases}
\end{gathered}
```

### 1.2.3. $`\text{F}_{64}`$
This section defines conversions from $`\text{F}_{32}, \text{U}_N`$ and $`\text{I}_N`$
to $`\text{F}_{32}`$
```math
\begin{gathered}
    \text{F}_{32} \to \text{F}_{64} (x) = x \\
    \text{U}_N \to \text{F}_{64} (x) = \text{even}_{\text{F64}} (x) \\
    \text{I}_N \to \text{F}_{64} (x) = \text{even}_{\text{F64}} (x)
\end{gathered}
```

### 1.2.4. $`\text{F}_{32}`$
This section defines conversion from $`\text{F}_{64}, \text{U}_N`$ and $`\text{I}_N`$
to $`\text{F}_{64}`$
```math
\begin{gathered}
    \text{F}_{64} \to \text{F}_{32} (x) = \text{even}_{\text{F32}} (x) \\
    \text{U}_N \to \text{F}_{32} (x) = \text{even}_{\text{F32}} (x) \\
    \text{I}_N \to \text{F}_{32} (x) = \text{even}_{\text{F32}} (x)
\end{gathered}
```

## 1.3. Rounding
This section defines different rounding functions for floats.

### 1.3.1. Rounding to integer
This section defines different rounding-to-integer methods for floats.
> [!NOTE]
> x86_64, aarch64 and rv64gc all have native opcodes for these rounding modes. \
> **ISA / IEEE 754 equivalent:**
> - trunc   = trunc     / roundTowardZero
> - nearest = nearest   / roundTiesToEven
> - floor   = floor     / roundTowardNegative
> - ceil    = ceil      / roundTowardPositive
```math
\begin{gathered}
    \text{floor} (x) = \lfloor x \rfloor \\ \\
    \text{ceil} (x) = \lceil x \rceil \\ \\
    \text{trunc} (x) =
    \begin{cases}
        \lfloor x \rfloor & \text{if } x \ge 0 \\
        \lceil x \rceil & \text{if } x \lt 0
    \end{cases} \\ \\
    \text{nearest}(x) =
    \begin{cases}
        \left \lfloor x + \dfrac{1} {2} \right \rfloor 
        & \text{if } \lfloor x \rfloor \equiv 1 \pmod{2} \\
        \left \lceil x - \dfrac{1} {2} \right \rceil 
        & \text{if } \lfloor x \rfloor \equiv 0 \pmod{2}
    \end{cases}
\end{gathered}
```

### 1.3.2. Rounding to $`\text{F}_{64}`$
This section defines rounding-to-$`\text{F}_{64}`$


```math
\begin{gathered}
    \text{even}_\text{F64}(x) =
    \begin{cases}
        x & \text{if } x \in \text{F}_{64} \\
        +\infty & \text{if } x \ge 2 ^ {1023} \times (2 - 2 ^ {-53}) \\
        -\infty & \text{if } x \le -2 ^ {1023} \times (2 - 2 ^ {-53}) \\
        -0 & \text{if } -2 ^ {-1075} \le x \lt 0 \\
        +0 & \text{if } 0 \lt x \le 2 ^ {-1075} \\
        \text{subF64}(x) & \text{otherwise}
    \end{cases} \\ \\
    \text{subF64}(x) =
    \begin{cases}
    s_1 & \text{if } (x - s_1) \lt (s_2 - x) \\
    s_2 & \text{if } (x - s_1) \gt (s_2 - x) \\
    s_1 & \text{if } (x - s_1) = (s_2 - x) \land 
    \dfrac{s_1} {s_2 - s_1} \in 2 \mathbb{Z} \\[0.8em]
    s_2 & \text{if } (x - s_1) = (s_2 - x) \land \dfrac{s_2} {s_2 - s_1} \in 2 \mathbb{Z}
    \end{cases} \\
    \text{where } s_1, s_2 \in \text{F}_{64}, \space s_1 \lt x \lt s_2,
    \space \{z \mid s_1 \lt z \lt s_2\} \cap \text{F}_{64} = \emptyset
\end{gathered}
```

### 1.3.3. Rounding to $`\text{F}_{32}`$
This section defines rounding-to-$`\text{F}_{32}`$

```math
\begin{gathered}
    \text{even}_\text{F32}(x) =
    \begin{cases}
        x & \text{if } x \in \text{F}_{32} \\
        +\infty & \text{if } x \ge 2 ^ {127} \times (2 - 2 ^ {-24}) \\
        -\infty & \text{if } x \le -2 ^ {127} \times (2 - 2 ^ {-24}) \\
        -0 & \text{if } -2 ^ {-150} \le x \lt 0 \\
        +0 & \text{if } 0 \lt x \le 2 ^ {-150} \\
        \text{subF32}(x) & \text{otherwise}
    \end{cases} \\ \\
    \text{subF32}(x) =
    \begin{cases}
    s_1 & \text{if } (x - s_1) \lt (s_2 - x) \\
    s_2 & \text{if } (x - s_1) \gt (s_2 - x) \\
    s_1 & \text{if } (x - s_1) = (s_2 - x) \land 
    \dfrac{s_1} {s_2 - s_1} \in 2 \mathbb{Z} \\[0.8em]
    s_2 & \text{if } (x - s_1) = (s_2 - x) \land \dfrac{s_2} {s_2 - s_1} \in 2 \mathbb{Z}
    \end{cases} \\
    \text{where } s_1, s_2 \in \text{F}_{32}, \space s_1 \lt x \lt s_2,
    \space \{z \mid s_1 \lt z \lt s_2\} \cap \text{F}_{32} = \emptyset
\end{gathered}
```

# 2. State
## 2.1. Stack
## 2.2. Linear Memory
## 2.3. Code
# 3. State Conversion
## 3.1. Stack
## 3.2. Linear Memory

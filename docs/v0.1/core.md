# Tenerite | v0.1 | Core.md
To make a valid implentation of a Tenerite VM, you must comply with this specification. <br>
This spec uses different math syntax which might be incompatible with normal math syntax, please reference the [math document](/docs/v0.1/math.md) if the meaning is unclear.

# 1. Types
## 1.1. Sets
This section defines all sets of $U_N$, $I_N$ and $F_{N,P}$ alongside the aliases $F_{16}, F_{32}$ and $F_{64}$
### 1.1.1. **Unsigned Integers**
```math
U_N = \left \{ 0, 1, 2, ... \thinspace , 2 ^ {N} - 1 \right \}
```
### 1.1.2. **Signed Integers**
> [!NOTE]
> The range is equal to that of two's complement
```math
I_N = \left \{- \left (2 ^ {N - 1} \right ), ... \thinspace , -1, 0, 1, ... \thinspace , 2 ^ {N - 1} - 1 \right \}
```
### 1.1.3. **Floats**
> This is an implementation of IEEE 754 in math.
```math
\begin{gathered}
\text{Norm}_{N, P} = \left \{ S \times \left (\dfrac{M} {2 ^ N} + 1 \right) \times 2 ^ {E - 2 ^ {P - 1} + 1} \; \middle | \; S \in \left \{-1, 1 \right \}, M \in \text{U}_N, E \in \left \{1, ... \thinspace , 2 ^ P - 2 \right \} \right \}\\
\text{Sub}_{N, P} = \left \{S \times \dfrac{M} {2 ^ N} \times 2 ^ {- \left (2 ^ {P - 1} - 2 \right )} \; \middle | \; S \in \left \{-1, 1 \right \}, M \in \text{U}_N \right \} \\
\text{Spec} = \left \{-\infty, +\infty, \text{NaN} \right \}\\
\text{F}_{N,P} = \text{Norm}_{N, P} \space \cup \space \text{Sub}_{N, P} \space \cup \space \text{Spec} \\ \\
\text{F}_{16} = \text{F}_{10, 5} \\
\text{F}_{32} = \text{F}_{23, 8} \\
\text{F}_{64} = \text{F}_{52, 11}
\end{gathered}
```

## 1.2. Conversions
This section defines conversions of elements in $U_N, I_N$ and $F_N$.
### 1.2.1. **Unsigned Integers**
**Conversion of $I_x$ to $U_x$:**
> Note: \
> This is a conversion from $I_x$ to $U_x$ according to two's complement.
```math
\text{Stated: } \text{I}_x \in \text{I}_N \\
\text{U}_x =
\begin{cases}
\text{I}_x & \text{if } \text{I}_x \ge 0 \\
2 ^ {N - 1} + \text{I}_x & \text{if } \text{I}_x \lt 0
\end{cases}
```
**Conversion of $\text{F}_{x}$ to $\text{U}_x$:**
> Note: \
> These are conversions according to IEEE 754.
```math
\begin{gathered}
\text{Stated}: F_x \in F_{16} \lor F_{32} \lor F_{64} \\
\text{sat}_n(x) =
\begin{cases}
\text{x} & \text{if } 0 \le x \le 2 ^ N \\
0 & \text{if } x \lt 0 \thinspace \lor x = \text{NaN} \\
2 ^ N & \text{if } x \gt 2 ^ N
\end{cases} \\
\text{truncation: } \text{U}_x =
\begin{cases}
\lfloor \text{F}_x \rfloor & \text{if } x \ge 0 \\
\lceil \text{F}_x \rceil & \text{if } x \lt 0
\end{cases} \\
\end{gathered}
```
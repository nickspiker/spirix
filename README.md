# Spirix

<div align="center">
  <img src="spirix.png" alt="Spirix Logo">
  <h3>Two's Complement Floating Point Arithmetic with Adjustable Precision</h3>
</div>

[![Crates.io](https://img.shields.io/crates/v/spirix.svg)](https://crates.io/crates/spirix)
[![Docs.rs](https://docs.rs/spirix/badge.svg)](https://docs.rs/spirix)
[![Website](https://img.shields.io/badge/website-holdmyoscilloscope.com-green.svg)](https://holdmyoscilloscope.com/spirix/)
[![License](https://img.shields.io/badge/license-Custom-blue.svg)](https://holdmyoscilloscope.com/spirix/license.html)

## ⚠️ Beta Warning

**This is beta software.** The 0.1.x line is the first release series on the production track: every operation carries class truth tables, values are checked against IEEE f64 / `Complex<f64>` oracles over a shared reference set, and the whole op surface is fuzzed for totality: no panics, no hangs, and every raw bit pattern (including non-canonical ones constructed thru the pub fields) classifies into exactly one state. The API and some semantics are still settling before 1.0, so validate results independently before trusting them in critical systems.

Current status:
- ✅ Core arithmetic (addition, subtraction, multiplication, division, modulus) with edge-case truth tables
- ✅ Mathematical functions (sqrt, pow, exp/ln/lb, trig, hyperbolic) with edge-case truth tables
- ✅ Complex number support with escaped-orientation preservation
- ✅ Conversions to/from IEEE f32/f64, integers, and `num_complex::Complex`
- ⚠️ API may still change before 1.0

> **Note:** 0.1.0 introduces the new binary representation for Scalars (implicit sign bit for normal numbers, gaining one bit of precision at every width, plus the AMBIG=0 exponent convention). It is a breaking change from the 0.0.x series: stored 0.0.x values are not compatible. Circles remain unchanged.

## Overview

Spirix is a high-performance numeric library that implements a fundamentally new approach to floating-point arithmetic by utilizing two's complement representation thruout the entire calculation pipeline. Unlike traditional floating-point implementations that use separate sign bit and magnitude representation, Spirix employs a continuous numeric representation with left-aligned normalized fractions and unbiased exponents.

This approach provides several key advantages:
- **Simplified arithmetic**: Eliminates many branches required by sign-bit implementations
- **Error tracking**: Preserves the origin of undefined operations (compared to a single generic NaN)
- **Continuous mathematics**: Values maintain orientation even beyond representation ranges
- **Customizable precision and range**: Independently choose fraction and exponent sizes
- **Complex number support**: Real and imaginary components share the same exponent for efficiency

## Architectural Foundations

### Two's Complement Representation

Spirix's core innovation is using two's complement representation for floating-point numbers, which enables:

- A continuous number line without discontinuity at zero
- Natural operation consistency across zero without special handling
- Elimination of sign-bit branches in arithmetic operations

Where traditional floating-point has a sign bit followed by exponent and mantissa:
```
IEEE-754: [sign bit][biased exponent][mantissa]
```

Spirix uses left-aligned two's complement fractions with unbiased two's compliment exponents:
```
Spirix: [normalized fraction][unbiased exponent]
```

This representation allows for:
- Ambiguous states (non-normal values) to be instantly recognized with a single exponent only check
- Branchless processing in most normal cases
- Continuous arithmetic without sign-specific branching

### State Classification System

Spirix introduces a novel normalization level system that encodes the normal/ambiguous state thru patterns in the most significant bits:

| MSB/N-level | Bit Pattern | Description | Symbol |
|-------|------------|-------------|--------|
| N-0  | □□□□□□□□ | Zero | [0] |
| N-0  | ■■■■■■■■ | General undefined | [℘] |
| N-1  | □■xxxxxx | Positive normal or exploded | [+#], [+↑] |
| N-1  | ■□xxxxxx | Negative normal or exploded | [-#], [-↑] |
| N-2  | □□■xxxxx | Positive vanished | [+↓] |
| N-2  | ■■□xxxxx | Negative vanished | [-↓] |
| N-3+ | □□□xxxxx | Various undefined states | [℘ 'state'] |
| N-3+ | ■■■xxxxx | Various undefined states | [℘ 'state'] |

Note that Zero and general undefined are uniform patterns, both of which have an ambiguous exponent. Each N level is distinguished by checking LSB (leading same bits). Ambiguous values are marked by having an exponent set to the lowest possible value in the exponent, referred to as AMBIGUOUS_EXPONENT. Ambiguous values include Zero, Infinity, Undefined, Vanished and Exploded. Exploded have LSB of one N-1 (same as normal states but with AMBIGUOUS_EXPONENT). Vanished have LSB of two with AMBIGUOUS EXPONENT. Undefined contain three or more LSB with AMBIGUOUS_EXPONENT. Zero contains a fraction of all zeros, allowing fast determination of a value's normality or ambiguous state without unnecessary testing or branching.

### Escaped Values

When a value exceeds the normal exponent range, Spirix doesn't simply truncate to infinity or zero. Instead, it creates an "escaped" phase that preserves sign or orientation information:

- **Exploded** values (↑): Extremely large numbers that maintain their sign/orientation
- **Vanished** values (↓): Extremely small numbers that maintain their sign/orientation

These escaped values continue to participate in all arithmetic operations under magnitude-class dominance rules: vanished is negligible against larger classes, infinity absorbs anything else, and exploded preserves its phase thru multiplication, division, and most addition/subtraction cases. Escaped Scalars maintain their sign; escaped Circles maintain their angle/complex orientation.

## The Type System

### Core Types

Spirix provides two primary numeric types:

1. **Scalar<F, E>**: Real numbers with fraction `F` and exponent `E`
2. **Circle<F, E>**: Complex numbers with fractions `F` and shared exponent `E`

Both types are parameterized to allow independent selection of fraction and exponent sizes based on application needs.

### Configurable Precision and Range

Spirix provides a flexible configuration system allowing independent selection of fraction and exponent sizes. This enables applications to precisely tune numerical behavior based on their specific needs.


Columns: precision as Scalar / Circle decimal digits per component (floored). Rows: approximate range of normal magnitudes.

| | 2.4 / 2.1 digits | 4.8 / 4.5 digits | 9.6 / 9.3 digits | 19.2 / 18.9 digits | 38.5 / 38.2 digits |
|-------|-----------|-----------|-----------|-----------|-----------|
| 10^±38.5 | F3E3<br>⟨i8, i8⟩ | F4E3<br>⟨i16, i8⟩ | F5E3<br>⟨i32, i8⟩ | F6E3<br>⟨i64, i8⟩ | F7E3<br>⟨i128, i8⟩ |
| 10^±9864 | F3E4<br>⟨i8, i16⟩ | F4E4<br>⟨i16, i16⟩ | F5E4<br>⟨i32, i16⟩ | F6E4<br>⟨i64, i16⟩ | F7E4<br>⟨i128, i16⟩ |
| 10^±(10^8.81) | F3E5<br>⟨i8, i32⟩ | F4E5<br>⟨i16, i32⟩ | F5E5<br>⟨i32, i32⟩ | F6E5<br>⟨i64, i32⟩ | F7E5<br>⟨i128, i32⟩ |
| 10^±(10^18.4) | F3E6<br>⟨i8, i64⟩ | F4E6<br>⟨i16, i64⟩ | F5E6<br>⟨i32, i64⟩ | F6E6<br>⟨i64, i64⟩ | F7E6<br>⟨i128, i64⟩ |
| 10^±(10^37.7) | F3E7<br>⟨i8, i128⟩ | F4E7<br>⟨i16, i128⟩ | F5E7<br>⟨i32, i128⟩ | F6E7<br>⟨i64, i128⟩ | F7E7<br>⟨i128, i128⟩ |

#### Past the primitive rungs

The fraction keeps climbing past `i128`. Each further rung doubles it again, held as a fixed array of 64-bit limbs in two's complement, exactly as the primitive rungs are, only longer. The exponent stays a primitive, `E4` to `E7`: it is only ever compared, added and subtracted, and `E7` already reaches 2^(2^127). These rungs do not pair with `E3`, because an exponent has to be able to count its own fraction's bits and 256 does not fit an `i8`. (`F7E3` is the one pairing at that edge: all its arithmetic is exact, its epsilon is below its range, and `exp`, `sin`, `cos` and `atan` lose their last digits to intermediate terms that vanish.)

| Rung | Fraction | Scalar digits | Types |
|------|----------|---------------|-------|
| F8 | 256 bits | 77 | `ScalarF8E4`…`ScalarF8E7`, `CircleF8E4`…`CircleF8E7` |
| F9 | 512 bits | 154 | `ScalarF9E4`…`CircleF9E7` |
| FA | 1024 bits | 308 | `ScalarFAE4`…`CircleFAE7` |
| FB | 2048 bits | 616 | `ScalarFBE4`…`CircleFBE7` |
| FC | 4096 bits | 1233 | `ScalarFCE4`…`CircleFCE7` |

The name is the width: `FA` is 2^0xA bits. These are ordinary Spirix types: `Copy`, no allocation, `no_std`, the same operators, classes, escapes and constants (computed to the full width), and every result floors at the type's width. Operators take two values of one type; crossing widths goes thru `From`, which is exact when widening and floors when narrowing. Rust primitives still mix directly.

```rust
use spirix::*;

let third = ScalarF9E6::ONE / ScalarF9E6::from(3);   // 154 digits of 0.333…
let wider = ScalarFAE6::from(&third);                // exact
let circumference = ScalarF8E6::TAU * 2;             // primitives mix as before
```

A value occupies its full width whatever it holds (a `ScalarFCE6` is 520 bytes), and the per-bit functions (`exp`, `ln`, `sin`, …) cost a multiply per fraction bit, so pick the rung the problem needs.

Scalar values are calculated as:
```
value = fraction × 2^exponent
```

Circle values have real and imaginary phases sharing a common exponent:
```
value = (real + imaginary × i) × 2^exponent
```

## States and Representations

### Normal Values [+#], [-#]

Normal values have definite magnitudes and participate fully in all arithmetic operations. They use the N0 storage convention: there is **no separate sign bit** at the MSB. Sign is encoded by the implicit complement of the MSB: stored MSB=1 reads as positive, stored MSB=0 reads as negative.

```
■xxxxxxx... - Positive normal numbers (stored MSB=1, implicit "0" above it → +)
□xxxxxxx... - Negative normal numbers (stored MSB=0, implicit "1" above it → -)
```

Normal numbers have:
- A non-ambiguous exponent
- A stored fraction whose MSB encodes sign by the ~MSB convention
- A definite magnitude

### Zero [0]

Zero is represented with a unique bit pattern in the fraction:

```
□□□□□□□□... - Zero
```
All zeros, with exponent equal to AMBIGUOUS_EXPONENT. (The fraction bits coincide with the boundary case of the negative-normal range; the ambiguous exponent is what distinguishes Zero.)

### Infinity [∞]

Infinity is represented with a unique bit pattern in the fraction:

```
■■■■■■■■... - Infinity
```
All ones, with exponent equal to AMBIGUOUS_EXPONENT.

### Escaped Values [↑], [↓]

When values exceed the representable range, they become "escaped" values. Unlike normal values, escaped patterns do carry an explicit sign bit at the MSB:

- **Exploded** values [↑]: Numbers too large to represent with current exponent range
  ```
  □■xxxxxx... N-1 fraction with AMBIGUOUS_EXPONENT - Positive exploded [+↑]
  ■□xxxxxx... N-1 fraction with AMBIGUOUS_EXPONENT - Negative exploded [-↑]
  ```

- **Vanished** values [↓]: Numbers too small to represent with current exponent range
  ```
  □□■xxxxx... N-2 fraction with AMBIGUOUS_EXPONENT - Positive vanished [+↓]
  ■■□xxxxx... N-2 fraction with AMBIGUOUS_EXPONENT - Negative vanished [-↓]
  ```
Escaped values maintain mathematical continuity and can participate in all arithmetic operations while preserving phase information.

### Undefined States [℘]

When operations produce mathematically undefined results, Spirix returns distinct undefined states that preserve the cause:

```
■■■■■■■■... with AMBIGUOUS_EXPONENT - General undefined
□□□■xxxx... with AMBIGUOUS_EXPONENT - Specific undefined states
■■■□xxxx... with AMBIGUOUS_EXPONENT - Specific undefined states
```

Undefined states propagate thru operations, preserving their cause.

## Display Output

Spirix's `Display` implementation renders normal values as plain signed numbers and reserves bracket notation for the special classes, so a Scalar holding 42 looks like a number, not a sentinel.

### Scalar

| Class | Format | Example |
|-------|--------|---------|
| Normal (in-window) | `±d.ddd…` | `+42`, `-3.14159265` |
| Normal (out-of-window) | `±d.ddd…×B^±exp` | `+9.99999997×A^-7`, `+1.23×A^+12` |
| Zero | `0` | `0` |
| Infinity | `⦉∞⦊` | `⦉∞⦊` |
| Exploded | `⦉±↑⦊` | `⦉+↑⦊`, `⦉-↑⦊` |
| Vanished | `⦉±↓⦊` | `⦉+↓⦊`, `⦉-↓⦊` |
| Undefined | `℘<reason>` | `℘⬇/⬇` (zero-over-zero), `℘⬆+⬆` (∞+∞), etc. |

Normal values always carry a sign (`+42` not `42`) so polarity is never silent. The decimal point is omitted for integers (`+42`, not `+42.0`) since the magnitude alone is unambiguous; non-integers get a decimal naturally (`+3.14159265`). Once a value exceeds the width window for the chosen `FxEy` (or falls below `base^-4`), the formatter switches to scientific notation `±d.ddd×B^±exp` where `B` is the digit character for the chosen base (so `A` = base-10, `G` = base-16, etc.).

### Circle

Circles always wrap in `⦇ ⦈` because the comma-separated `real,imag` pair would be ambiguous on its own:

| Class | Format | Example |
|-------|--------|---------|
| Normal | `⦇±real,±imag⦈` | `⦇+3,+4⦈`, `⦇-2.5,+1.75⦈` |
| Normal (out-of-window) | `⦇±r.rrr,±i.iii⦈×B^±exp` | `⦇+0.99,+1.99⦈×A^-6` |
| Zero | `⦇0⦈` | `⦇0⦈` |
| Infinity | `⦇∞⦈` | `⦇∞⦈` |
| Exploded | `⦇↑±dir_r,↑±dir_i⦈` | `⦇↑+0.89442719,↑+0.44721359⦈` (preserves angle) |
| Vanished | `⦇↓±dir_r%,↓±dir_i%⦈` | `⦇↓+0.89%,↓+0.44%⦈` |
| Undefined | `℘<reason>` | `℘⬇/⬇` |

Escape-class Circles include the unit-direction (phase) digits because that's the only information the class still carries; magnitude is what was lost, direction survives.

### Format specifiers

| Specifier | Meaning | Example output for `ScalarF5E3::from(255)` |
|-----------|---------|--------------------------------------------|
| `{}` | Default (base 10) | `+255` |
| `{:.2}` | Base 2 (binary) | `+11111111` |
| `{:.16}` | Base 16 (hex) | `+FF` |
| `{:.36}` | Base 36 | `+73` |
| `{:N}` | Width = N digits | `{:4}` → `+255`, `{:2}` → `+2.5×A^+2` |
| `{:N.B}` | N digits in base B | `{:16.16}` for 16 hex digits |
| `{:#}` | Scalar only: digits emitted as the codepoints U+0010 + digit instead of ASCII, for a font that draws its own numerals there; bases 2-16, ignored above | `+` then U+0012 U+0015 U+0015 |
| `{:?}` | Debug (raw bits) | binary representation of fraction and exponent |
| `{:#?}` | Debug (colourized) | binary with class markers |

Precision picks the base (any base 2-36), width controls how many digits before scientific notation kicks in. The base letter in the `×B^` suffix follows the same digit alphabet: `0`-`9` then `A`-`Z`, so base-10 reads as `×A^`, base-16 as `×G^`, etc.

## Mathematical Operations

### Arithmetic Operations
Rust primitives like `f32` and `i8` convert to Scalar automatically. A Circle constructs from either a single real value (imaginary becomes zero), like `CircleF3E3::from(3)` or `CircleF3E3::from(my_scalar)`, or from a `(real, imag)` tuple, where the two values can be any mix of Scalar-convertible types: `CircleF5E4::from((my_scalar, 7i8))`. Note the double parens: `from((r, i))` takes one tuple argument, while `from(r, i)` won't compile. Circles also convert to and from `num_complex::Complex<f32>` / `Complex<f64>` directly, like `CircleF5E4::from(Complex::new(1.5, 2.0))`. Going the other way, `circle.r()` and `circle.i()` extract the real and imaginary components as Scalars.

Conversion edge semantics, both directions:

| IEEE → Spirix | | Spirix → IEEE | |
|---|---|---|---|
| `NaN` | `[℘]` | `[℘]` | `NaN` |
| `±inf` | `[±↑]` (sign kept) | `[±↑]` | `±inf` |
| `±0.0` | `[0]` (Spirix zero is signless) | `[±↓]` | `±0.0` (sign kept in IEEE's signed zero) |
| subnormal | `[↓]` or normal, by the target width's range | `[∞]` | `NaN` (the unsigned point-at-infinity has no IEEE sign to give) |

Integer casts (`to_i32()` etc.) **floor** rather than truncate (`(-2.9).to_i32() == -3`), consistent with Spirix's floor-based `frac`, division, and modulus, and unlike Rust's toward-zero `as`. Out-of-range saturates (`[↑]` → `MAX`, `[-↑]` → `MIN`), `[℘]` → 0 (the Rust NaN-cast convention), and `[±↓]` → 0.

### Truth Tables

**Classes:**

| Tag | Meaning |
|-----|---------|
| `[0]` | Zero |
| `[↓]` | Vanished: nonzero but too small to represent (sign preserved) |
| `[#]` | Normal value (sign preserved) |
| `[↑]` | Exploded: too large to represent (sign preserved) |
| `[∞]` | Infinity: unsigned point-at-infinity |
| `[℘?]` | Undefined; specific sub-states spell out the cause (e.g. `[℘ ⬆+⬆]`) |

**Grouping shorthand** used inside cells when the exact class depends on magnitudes:
`[⬆]` = *transfinite* (`[↑]` or `[∞]`); `[⬇]` = *negligible* (`[0]` or `[↓]`).
Sub-state tags like `[℘ +⬆]` identify the *reason* the result is undefined and are
catalogued in the [Undefined State Catalog](#undefined-state-catalog).

**Reading the tables.** Binary tables are `col OP row → result`: the column label is the left operand and the row label the right one (the subtrahend, the divisor, the period). The Power table is the exception, with the base in the row and the exponent in the column. When a cell lists
several classes (e.g. `[#], [↓], [↑]`), any of them is possible depending on the
exact magnitudes involved. Cells written `X / Y` resolve to `X` when signs agree
and `Y` when they differ. Unary tables read `Input → Output`; signed classes are
split into separate rows (`[+#]` / `[-#]`) when the op treats them differently and
collapsed as `[±#]` when it doesn't.

#### Bitwise NOT

Bit-flip preserves class for everything except `[0] ↔ [∞]`, which swap because
`00…0` and `11…1` share the ambiguous-exponent slot. Sign flips within preserved
classes since the stored MSB flips.

| Input | Output |
|-------|--------|
| `[0]` | `[∞]` |
| `[+↓]` | `[-↓]` |
| `[-↓]` | `[+↓]` |
| `[+#]` | `[-#]` |
| `[-#]` | `[+#]` |
| `[+↑]` | `[-↑]` |
| `[-↑]` | `[+↑]` |
| `[∞]` | `[0]` |
| `[℘?]` | `[℘?]` |

#### Bitwise AND

`[0]` is the absorber (`[0] & X = [0]`, since all-zeros erases any pattern) and
`[∞]` is the identity (`[∞] & X = X`, since all-ones leaves every bit alone).
Both are alignment-independent. Escape operands (`[↓]`, `[↑]`) paired with a
normal produce `[℘&]`; the ambiguous exponent can't align with a real one.
Escape-with-escape and `[#] & [#]` can miss each other bitwise and collapse
to `[0]` or `[↓]`.

| & | [0] | [↓] | [#] | [↑] | [∞] | [℘?] |
|---|-----|-----|-----|-----|-----|------|
| **[0]** | [0] | [0] | [0] | [0] | [0] | [℘?] |
| **[↓]** | [0] | [℘&] | [℘&] | [0], [↑]| [↓] | [℘?] |
| **[#]** | [0] | [℘&] | [#], [0], [↓] | [℘&] | [#] | [℘?] |
| **[↑]** | [0] | [0], [↑] | [℘&] | [℘&] | [↑] | [℘?] |
| **[∞]** | [0] | [↓] | [#] | [↑] | [∞] | [℘?] |
| **[℘¿]** | [℘¿] | [℘¿] | [℘¿] | [℘¿] | [℘¿] | [℘?] |

#### Bitwise OR

`[0]` is the identity (`[0] | X = X`) and `[∞]` is the absorber (`[∞] | X = [∞]`,
since all-ones dominates any pattern), the dual of AND. Both are alignment-
independent. Escape operands paired with a normal produce `[℘|]` for the same
ambiguous-exponent reason. Escape-with-escape combines directly at the shared
ambiguous frame, so `[↓] | [↑]` lands in `[↓]` or `[↑]` depending on signs.

| \| | [0] | [↓] | [#] | [↑] | [∞] | [℘?] |
|----|-----|-----|-----|-----|-----|------|
| **[0]** | [0] | [↓] | [#] | [↑] | [∞] | [℘?] |
| **[↓]** | [↓] | [℘\|] | [℘\|] | [↓], [↑] | [∞] | [℘?] |
| **[#]** | [#] | [℘\|] | [#], [↓] | [℘\|] | [∞] | [℘?] |
| **[↑]** | [↑] | [↓], [↑] | [℘\|] | [℘\|] | [∞] | [℘?] |
| **[∞]** | [∞] | [∞] | [∞] | [∞] | [∞] | [∞] |
| **[℘¿]** | [℘¿] | [℘¿] | [℘¿] | [℘¿] | [℘¿] | [℘?] |

#### Bitwise XOR

`[0]` is the identity (`[0] ⊻ X = X`) and `[∞]` inverts (`[∞] ⊻ X = ~X`, the
NOT table applied to `X`). Both are alignment-independent. Escape operands
paired with a normal produce `[℘⊻]` (ambiguous exponent can't align). At the
shared ambiguous frame, `[↓] ⊻ [↑]` collapses cleanly to `[↑]`: opposite-rank
bit patterns XOR to N-1 regardless of sign. Self-XOR of identical normal
values cancels to `[0]`.

| ⊻ | [0] | [↓] | [#] | [↑] | [∞] | [℘?] |
|---|-----|-----|-----|-----|-----|------|
| **[0]** | [0] | [↓] | [#] | [↑] | [∞] | [℘?] |
| **[↓]** | [↓] | [℘⊻] | [℘⊻] | [↑] | [↓] | [℘?] |
| **[#]** | [#] | [℘⊻] | [0], [↓], [#] | [℘⊻] | [#] | [℘?] |
| **[↑]** | [↑] | [↑] | [℘⊻] | [℘⊻] | [↑] | [℘?] |
| **[∞]** | [∞] | [↓] | [#] | [↑] | [0] | [℘?] |
| **[℘¿]** | [℘¿] | [℘¿] | [℘¿] | [℘¿] | [℘¿] | [℘?] |

#### Addition

Addition follows magnitude-class dominance: when one operand is utterly negligible against the other, the larger class wins and carries its phase. Vanished is negligible against everything larger; it cannot move exploded back into normal range, nor affect infinity. **Infinity absorbs everything**; it is the singularity reached only by `n / 0`, and negation of infinity is a no-op, so there is no `∞ − ∞` problem (it just stays `∞`). Indeterminate cells remain only where partial cancellation could land the result anywhere: normal against exploded (phases unknown, could cancel back into normal range), and same-class collisions where opposing phases could partially cancel. Adding two normals can land anywhere in `[0]`, `[↓]`, `[#]`, or `[↑]` depending on magnitudes and phases. Zero is the exact additive identity; zero cells pass the other operand thru unchanged.

| + | [0] | [↓] | [#] | [↑] | [∞] | [℘?] |
|---|-----|-----|-----|-----|-----|------|
| **[0]** | [0] | [↓] | [#] | [↑] | [∞] | [℘?] |
| **[↓]** | [↓] | [℘↓+↓] | [#] | [↑] | [∞] | [℘?] |
| **[#]** | [#] | [#] | [0], [#], [↓], [↑] | [℘ ⬆+] | [∞] | [℘?] |
| **[↑]** | [↑] | [↑] | [℘ +⬆] | [℘ ⬆+⬆] | [∞] | [℘?] |
| **[∞]** | [∞] | [∞] | [∞] | [∞] | [∞] | [℘?] |
| **[℘¿]** | [℘¿] | [℘¿] | [℘¿] | [℘¿] | [℘¿] | [℘?] |

#### Subtraction

Each cell shows `col − row` (the row label is the subtrahend). Same magnitude-class dominance applies as in addition, and since `−∞ = ∞` is a no-op (signless infinity), `[a] − [∞] = [∞]` for any `a` and `[∞] − [∞] = [∞]`. Vanished is negligible against larger classes. Subtracting a normal involves a negation step that can spill into edge classes (MIN normal → `+exploded`), giving multi-outcome cells in the `[#]` row's `[0]` and `[↓]` columns. Zero cells pass the other operand thru unchanged.

| - | [0] | [↓] | [#] | [↑] | [∞] | [℘?] |
|---|-----|-----|-----|-----|-----|------|
| **[0]** | [0] | [↓] | [#] | [↑] | [∞] | [℘?] |
| **[↓]** | [↓] | [℘↓-↓] | [#] | [↑] | [∞] | [℘?] |
| **[#]** | [#], [↓], [↑] | [#], [↓], [↑] | [0], [#], [↓], [↑] | [℘ ⬆-] | [∞] | [℘?] |
| **[↑]** | [↑] | [↑] | [℘ -⬆] | [℘ ⬆-⬆] | [∞] | [℘?] |
| **[∞]** | [∞] | [∞] | [∞] | [∞] | [∞] | [℘?] |
| **[℘¿]** | [℘¿] | [℘¿] | [℘¿] | [℘¿] | [℘¿] | [℘?] |

#### Multiplication

Classes combine multiplicatively; the two indeterminate forms are
`[0] × [∞]` (both directions), producing `[℘⬆×⬇]` / `[℘⬇×⬆]`. Vanished × vanished
stays `[↓]`; exploded × exploded goes to `[↑]`.

| × | [0] | [↓] | [#] | [↑] | [∞] | [℘?] |
|---|-----|-----|-----|-----|-----|------|
| **[0]** | [0] | [0] | [0] | [0] | [℘⬆×⬇] | [℘?] |
| **[↓]** | [0] | [↓] | [↓] | [℘⬆×⬇] | [∞] | [℘?] |
| **[#]** | [0] | [↓] | [#], [↓], [↑] | [↑] | [∞] | [℘?] |
| **[↑]** | [0] | [℘⬇×⬆] | [↑] | [↑] | [∞] | [℘?] |
| **[∞]** | [℘⬇×⬆] | [∞] | [∞] | [∞] | [∞] | [℘?] |
| **[℘¿]** | [℘¿] | [℘¿] | [℘¿] | [℘¿] | [℘¿] | [℘?] |

#### Division

Inverse of multiplication: `[X] ÷ [0] = [∞]` for any finite `[X]`, and `[X] ÷ [∞] = [0]`.
The indeterminate forms are `[0] ÷ [0]` / `[↓] ÷ [↓]` (`[℘ ⬇/⬇]`) and `[↑] ÷ [↑]` /
`[∞] ÷ [∞]` (`[℘ ⬆/⬆]`).

| ÷ | [0] | [↓] | [#] | [↑] | [∞] | [℘?] |
|---|-----|-----|-----|-----|-----|------|
| **[0]** | [℘ ⬇/⬇] | [∞] | [∞] | [∞] | [∞] | [℘?] |
| **[↓]** | [0] | [℘ ⬇/⬇] | [↑] | [↑] | [∞] | [℘?] |
| **[#]** | [0] | [↓] | [#], [↓], [↑] | [↑] | [∞] | [℘?] |
| **[↑]** | [0] | [↓] | [↓] | [℘ ⬆/⬆] | [∞] | [℘?] |
| **[∞]** | [0] | [0] | [0] | [0] | [℘ ⬆/⬆] | [℘?] |
| **[℘¿]** | [℘¿] | [℘¿] | [℘¿] | [℘¿] | [℘¿] | [℘?] |

#### Proper Modulus

Each cell shows `col % row` (the row label is the period). Sign of the result
follows the period, not the moduland, so `[↓] % [↑]` resolves to `[↓]` when
signs agree and `[↑]` when they don't. Row header
distinguishes `[↑]` vs `[∞]` even when output tags are identical, because the
undefined sub-states differ.

| % | [0] | [↓] | [#] | [↑] | [∞] | [℘?] |
|---|-----|-----|-----|-----|-----|------|
| **[0]** | [0] | [0] | [0] | [0] | [0] | [℘?] |
| **[↓]** | [0] | [℘↓%↓] | [℘%↓] | [℘⬆%] | [℘⬆%] | [℘?] |
| **[#]** | [0] | [↓] / [#] | [0], [↓], [#] | [℘⬆%] | [℘⬆%] | [℘?] |
| **[↑]** | [0] | [↓] / [↑] | [#] / [℘%⬆] | [℘⬆%⬆] | [℘⬆%⬆] | [℘?] |
| **[∞]** | [0] | [℘%⬆] | [℘%⬆] | [℘⬆%⬆] | [℘⬆%⬆] | [℘?] |
| **[℘¿]** | [℘¿] | [℘¿] | [℘¿] | [℘¿] | [℘¿] | [℘?] |

#### Power (`base ^ p`)

`x^0 = 1` for any finite `x` (including `0^0 = 1`), and a zero base resolves purely by the exponent's sign: `0^(+) = 0`, `0^(−) = ∞`. An **integer** exponent is defined for any base sign (exponentiation by squaring keeps parity: `(-3)² = 9`, `(-3)³ = -27`); a **non-integer** exponent of a negative base has no real value (`℘-^`).

Escaped bases resolve much further than a blanket undefined, because the escape still carries its sign/orientation. With `m·2^E` (significand `m` stored, integer exponent `E` lost past the range boundary):

- **integer p**: `(m·2^E)^p = m^p · 2^(pE)`: `pE` is still an integer, still hidden, so class, parity sign, AND phase all survive thru the multiply chain. `x^1 ≡ x` holds for escaped values, and `pow(x, 2) ≡ x.square()`.
- **non-integer |p| > 1, positive base**: the class is determinate (`tiny^p` stays tiny, `huge^p` stays huge; `p < 0` inverts thru the reciprocal) but the fractional part of `pE` bleeds into the significand with `E` unknown, so the phase is honestly lost → canonical escaped. (A Circle does better: its angle rotates to `p·θ` without touching the hidden magnitude, so escaped Circles keep exact orientation even here.)
- **non-integer 0 < |p| < 1**: `tiny^p` can re-enter normal range (`(2^-1000)^0.01 = 2^-10`), so the class itself is indeterminate → `℘↓^` / `℘⬆^`.
- **escaped exponent**: magnitude dominance resolves a positive base (`↓^↑ = ↓`, `↓^-↑ = ↑`), but a transfinite exponent's parity is unknowable, so a negative base → `℘^⬆`. A normal positive base resolves the same way from which side of one it is on: `2^↑ = ↑`, `2^-↑ = ↓`, `0.5^↑ = ↓`, with the significand lost (canonical escaped). Dominance is checked at the range boundary: the result leaves when the base raised to the largest normal of the exponent's sign has already left, which is every base on every type but `F7E3`, where a base within a few last places of one is still in range there and gives `℘^⬆`. For a Circle this holds where there is no angle to lose, a base on the positive real axis and an exploded exponent on the real axis, and the result is on the positive real axis exactly; any other base or exponent direction would rotate by an unknowable amount and stays `℘^⬆`.

Reading: columns are the exponent's class (`[±#]` = normal split by sign where it matters); `X / Y` resolves to `X` for a positive exponent and `Y` for a negative one.

| ^ | [0] | [↓] | [#] | [↑] | [∞] | [℘?] |
|---|-----|-----|-----|-----|-----|------|
| **base [0]** | [#] =1 | [0] / [∞] | [0] / [∞] | [0] / [∞] | [0] / [∞] | [℘?] |
| **base [↓]** | [#] =1 | [℘^↓] | int p: [↓] / [↑] with phase · frac \|p\|>1: [↓] / [↑] canonical · frac \|p\|<1: [℘↓^] | [↓] / [↑] (neg base: [℘^⬆]) | [℘^⬆] | [℘?] |
| **base [#]** | [#] =1 | [℘^↓] | [#], [↓], [↑] (neg base, frac p: [℘-^]) | above one: [↑] / [↓] · below one: [↓] / [↑] · one: [#] =1 (neg base, or still in range at the boundary: [℘^⬆]) | [℘^⬆] | [℘?] |
| **base [↑]** | [#] =1 | [℘^↓] | int p: [↑] / [↓] with phase · frac \|p\|>1: [↑] / [↓] canonical · frac \|p\|<1: [℘⬆^] | [↑] / [↓] (neg base: [℘^⬆]) | [℘^⬆] | [℘?] |
| **base [∞]** | [#] =1 | [∞] / [0] | [∞] / [0] | [∞] / [0] | [∞] / [0] | [℘?] |
| **[℘¿]** | [℘¿] | [℘¿] | [℘¿] | [℘¿] | [℘¿] | [℘?] |

### Equality and Ordering

Spirix comparison semantics are **strict**: equality is only ever asserted between values the representation can actually vouch for.

- **Normal values and Zero** compare exactly: `a == a`, total ordering among themselves.
- **Escaped values order against normals** where the answer is knowable: `[↑] > any normal`, `[↓] <` any normal of larger magnitude, `[-↓] < [+↓]`.
- **`℘`, `∞`, `[↑]`, `[↓]` never compare equal to anything, including themselves.** Two exploded values with identical stored phase may still be *different* true magnitudes; claiming equality would be a lie. This is NaN-style strictness, applied to every class that has lost information.
- `partial_cmp` returns `None` for the unordered pairs (`℘` vs anything, `∞` vs finite), so `sort_by(|a, b| a.partial_cmp(b).unwrap())` **will panic** on escaped data, deliberately. Filter or classify first.
- Want bit identity? The representation is fully exposed: compare `a.fraction == b.fraction && a.exponent == b.exponent` directly. No bias, no hidden payload bits: what you see is the whole value.

### Unary Operations

Single-argument ops. Signed classes split into `[+X]` / `[-X]` rows when the op
treats them differently.

#### Negation (`-x`)

Sign flips for any value that has one. Signless classes (`[0]`, `[∞]`, `[℘?]`)
pass thru unchanged; there's no sign to flip. Normal values can escape
their class at the exponent boundaries: negating `pos_one_normal` at `MIN_EXP`
drops the result to `neg_one_vanished` (the extra exp step falls below valid
range); negating `neg_one_normal` at `MAX_EXP` bumps to `pos_one_exploded`.

| Input | Output |
|-------|--------|
| `[0]` | `[0]` |
| `[+↓]` | `[-↓]` |
| `[-↓]` | `[+↓]` |
| `[+#]` | `[-#]` or `[-↓]` (pos_one_normal at MIN_EXP escapes to vanished) |
| `[-#]` | `[+#]` or `[+↑]` (neg_one_normal at MAX_EXP escapes to exploded) |
| `[+↑]` | `[-↑]` |
| `[-↑]` | `[+↑]` |
| `[∞]` | `[∞]` |
| `[℘?]` | `[℘?]` |

#### Square Root

Negative input has no real square root (`[℘√-]`). Escaped inputs can't commit to
an output class without resolving their magnitude, so `[+↓]`, `[+↑]` map to
specific undefined sub-states.

| Input | Output |
|-------|--------|
| `[0]` | `[0]` |
| `[+↓]` | `[℘√↓]` |
| `[-↓]` | `[℘√-]` |
| `[+#]` | `[+#]` |
| `[-#]` | `[℘√-]` |
| `[+↑]` | `[℘√↑]` |
| `[-↑]` | `[℘√-]` |
| `[∞]` | `[∞]` |
| `[℘?]` | `[℘?]` |

#### Binary Logarithm (`lb`) and Natural Log (`ln`)

Same class behavior; `ln` is just `lb × ln(2)`. Non-positive inputs have no real
log; positive normal inputs yield sign-varying output since `log(x)` crosses zero
at `x = 1`.

| Input | Output |
|-------|--------|
| `[0]` | `[∞]` (singular infinity, log(0) is unbounded) |
| `[+↓]` | `[℘ ⬇@]` |
| `[-↓]` | `[℘ -@]` |
| `[+#]` | `[-#], [0], [+#]` (sign depends on whether input < 1, = 1, or > 1) |
| `[-#]` | `[℘ -@]` |
| `[+↑]` | `[℘ ⬆@]` |
| `[-↑]` | `[℘ -@]` |
| `[∞]` | `[∞]` |
| `[℘?]` | `[℘?]` |

#### Exponential (`exp` = e^x) and Binary Exponential (`powb` = 2^x)

Same class behavior; different bases don't change the table. Negligible inputs
(`[0]`, `[±↓]`) land at `1` since `e^0 = 2^0 = 1`. `[-↑]` rigorously collapses
to `[+↓]` and `[+↑]` to `[+↑]`: the magnitude is past the largest normal, so the result is out of range on the matching side, with its significand lost (canonical escaped).

| Input | Output |
|-------|--------|
| `[0]` | `[+#]` (= 1) |
| `[+↓]` | `[+#]` (≈ 1, slightly above) |
| `[-↓]` | `[+#]` (≈ 1, slightly below) |
| `[+#]` | `[+#]` or `[+↑]` (large positive input may overflow) |
| `[-#]` | `[+#]` or `[+↓]` or `[0]` (large negative input may underflow) |
| `[+↑]` | `[+↑]` |
| `[-↑]` | `[+↓]` |
| `[∞]` | `[∞]` |
| `[℘?]` | `[℘?]` |

#### Square

Sign always collapses to positive (`x² ≥ 0`). Class is preserved for escapes;
normals can move up or down the class ladder depending on magnitude.

| Input | Output |
|-------|--------|
| `[0]` | `[0]` |
| `[±↓]` | `[+↓]` |
| `[±#]` | `[+↓]`, `[+#]`, or `[+↑]` |
| `[±↑]` | `[+↑]` |
| `[∞]` | `[∞]` |
| `[℘?]` | `[℘?]` |

#### Trigonometric Operations

`sin`, `cos`, and `atan` output bounded ranges, so escaped inputs lose phase
information and map to specific undefined sub-states. `tan` has poles at
odd multiples of π/2 (normal inputs near those poles can escape to any class).
`asin` and `acos` carry a hard domain restriction of `|x| ≤ 1`.

##### `sin` (output ∈ [-1, 1])

| Input | Output |
|-------|--------|
| `[0]` | `[0]` |
| `[+↓]` | `[+↓]` (≈ x for small x) |
| `[-↓]` | `[-↓]` |
| `[+#]` \| `[-#]` | `[0]`, `[±↓]`, `[±#]` (any value in `[-1, 1]`, depends on angle) |
| `[±↑]` | `[℘ s]` (phase unresolvable) |
| `[∞]` | `[℘ s]` |
| `[℘?]` | `[℘?]` |

##### `cos` (output ∈ [-1, 1])

| Input | Output |
|-------|--------|
| `[0]` | `[+#]` (= 1) |
| `[±↓]` | `[+#]` (≈ 1) |
| `[+#]` \| `[-#]` | `[-#]`, `[0]`, `[±↓]`, `[+#]` (any value in `[-1, 1]`) |
| `[±↑]` | `[℘ c]` |
| `[∞]` | `[℘ c]` |
| `[℘?]` | `[℘?]` |

##### `tan` (unbounded; poles at odd multiples of π/2)

| Input | Output |
|-------|--------|
| `[0]` | `[0]` |
| `[+↓]` | `[+↓]` |
| `[-↓]` | `[-↓]` |
| `[+#]` \| `[-#]` | `[±#]`, `[±↓]`, `[±↑]`, `[∞]` (near-pole inputs escape) |
| `[±↑]` | `[℘ t]` |
| `[∞]` | `[℘ t]` |
| `[℘?]` | `[℘?]` |

##### `asin` (domain |x| ≤ 1, output ∈ [-π/2, π/2])

| Input | Output |
|-------|--------|
| `[0]` | `[0]` |
| `[+↓]` | `[+↓]` |
| `[-↓]` | `[-↓]` |
| `[+#]` | `[+#]` if ≤ 1, else `[℘ S]` |
| `[-#]` | `[-#]` if ≥ -1, else `[℘ S]` |
| `[±↑]` \| `[∞]` | `[℘ S]` (always out of domain) |
| `[℘?]` | `[℘?]` |

##### `acos` (domain |x| ≤ 1, output ∈ [0, π])

| Input | Output |
|-------|--------|
| `[0]` | `[+#]` (= π/2) |
| `[±↓]` | `[+#]` (≈ π/2) |
| `[+#]` | `[0]` or `[+#]` if ≤ 1, else `[℘ C]` (acos(1) = 0) |
| `[-#]` | `[+#]` if ≥ -1, else `[℘ C]` |
| `[±↑]` \| `[∞]` | `[℘ C]` |
| `[℘?]` | `[℘?]` |

##### `atan` (no domain restriction, output ∈ (-π/2, π/2))

| Input | Output |
|-------|--------|
| `[0]` | `[0]` |
| `[+↓]` | `[+↓]` |
| `[-↓]` | `[-↓]` |
| `[+#]` | `[+#]` |
| `[-#]` | `[-#]` |
| `[+↑]` | `[+#]` (→ π/2) |
| `[-↑]` | `[-#]` (→ -π/2) |
| `[∞]` | `[℘ ±∅]` (unsigned infinity, direction undetermined) |
| `[℘?]` | `[℘?]` |

Hyperbolic variants (`sinh`/`cosh`/`tanh`) follow the unbounded-growth pattern of
`exp`/`powb` on magnitude rather than the wrapping pattern of their circular
counterparts, and an escaped input keeps its class: `sinh` maps `[±↓]` to `[±↓]`
and `[±↑]` to `[±↑]`, `cosh` maps `[±↓]` to 1 and `[±↑]` to `[+↑]`, and both
map `[∞]` to `[∞]`. `tanh` maps `[±↓]` to `[±↓]`, saturates `[±↑]` to ±1, and
returns `[℘ ±∅]` for `[∞]`.

Spirix Rust native operations supported:

# Spirix Mathematical Operations

## Basic Arithmetic Operations
```rust
// Basic operations
let sum = a + b;      // Addition
let diff = a - b;     // Subtraction
let product = a * b;  // Multiplication
let quotient = a / b; // Division
let remainder = a % b;           // Mathematical remainder
let component_mod = a.modulo(b); // Component-wise remainder (for Circle)
let negated = -a;     // Negation
let reciprocal = a.reciprocal();  // 1/a

// Safe aligned bitwise operations
let bit_and = a & b;      // Bitwise AND
let bit_or = a | b;       // Bitwise OR
let bit_xor = a ^ b;      // Bitwise XOR
let bit_not = !a;         // Bitwise NOT
let left_shift = a << 2;  // Left shift by integer (multiply by 2^2)
let right_shift = a >> 1; // Right shift by integer (divide by 2^1)
```

## Complex Number Operations
```rust
// Complex-specific operations
let conj = z.conjugate();                // Complex conjugate
let mag = z.magnitude();                 // Distance from origin
let mag_squared = z.magnitude_squared(); // Squared magnitude (faster)
let unit = z.sign();                     // Unit vector in same direction
let components = (z.r(), z.i());         // Extract real and imaginary parts as Scalars
```

## Power and Logarithmic Functions
```rust
// Power operations
let squared = x.square(); // x*x
let root = x.sqrt();      // Square root
let result = x.pow(y);    // Power

// Logarithmic operations
let natural_log = x.ln();     // Natural logarithm (base e)
let binary_log = x.lb();      // Binary logarithm (base 2)
let custom_log = x.log(base); // Logarithm with custom base
let exponential = x.exp();    // e^x
let power_of_two = x.powb();  // 2^x
```

## Trigonometric Functions
```rust
// Standard trigonometric functions
let sine = x.sin();    // Sine
let cosine = x.cos();  // Cosine
let tangent = x.tan(); // Tangent

// Inverse trigonometric functions
let arcsine = x.asin();    // Arc sine
let arccosine = x.acos();  // Arc cosine
let arctangent = x.atan(); // Arc tangent
let atan2 = y.atan2(x);    // Two-argument arctangent

// Hyperbolic functions
let hyperbolic_sine = x.sinh();             // Hyperbolic sine
let hyperbolic_cosine = x.cosh();           // Hyperbolic cosine
let hyperbolic_tangent = x.tanh();          // Hyperbolic tangent
let inverse_hyperbolic_sine = z.asinh();    // Inverse hyperbolic sine (Circle only)
let inverse_hyperbolic_cosine = z.acosh();  // Inverse hyperbolic cosine (Circle only)
let inverse_hyperbolic_tangent = z.atanh(); // Inverse hyperbolic tangent (Circle only)
```

## Integer-Related Operations
```rust
// Integer functions
let floor_value = x.floor(); // Greatest integer ≤ x
let ceiling = x.ceil();      // Smallest integer ≥ x
let rounded = x.round();     // Nearest integer, ties to even
let fractional = x.frac();   // Part after decimal

// Number properties
let is_integer = x.is_integer();       // Checks if value is an integer
let is_contiguous = x.is_contiguous(); // Checks if in contiguous range
let is_prime = x.is_prime();           // Tests for primality (needs the `prime` feature)
```

## Special Value Testing
```rust
// State testing
let normal = x.is_normal();         // Standard numeric value
let zero = x.is_zero();             // Actual Zero
let negligible = x.is_negligible(); // Zero or vanished
let tiny = x.vanished();            // Escaped small value
let huge = x.exploded();            // Escaped large value
let undefined = x.is_undefined();   // Undefined state
let finite = x.is_finite();         // Normal or Zero

// Sign testing
let positive = x.is_positive(); // Greater than Zero
let negative = x.is_negative(); // Less than Zero
```

## Random Number Generation
```rust
// Random values (need the `rand` feature, on by default)
let uniform = ScalarF5E3::random();        // Uniform over [-1, +1): exact -1 is drawable, +1 is not (two's-complement asymmetry). Fresh full-width significand at every scale, no zero-fill near zero; the sub-range tail becomes vanished-with-random-phase, never a silent zero.
let gaussian = ScalarF6E4::random_gauss(); // Normal distribution

// For complex numbers
let complex_uniform = CircleF7E5::random();        // Uniform inside unit circle
let complex_gaussian = CircleF4E4::random_gauss(); // Normal distribution
```

## Value Comparison Operations
```rust
// Min, max, clamp
let minimum = a.min(b);              // Smaller value
let maximum = a.max(b);              // Larger value
let constrained = x.clamp(min, max); // Value within bounds
```

## Undefined State Catalog

Spirix tracks the cause of undefined operations with specific bit patterns:

| Undefined State | Description |
|-----------------|-------------|
| `℘ ⬆+⬆` | Transfinite value addition with transfinite value |
| `℘ ⬆-⬆` | Transfinite value subtraction with transfinite value |
| `℘ ↓+↓` | Vanished value addition with vanished value |
| `℘ ↓-↓` | Vanished value subtraction with vanished value |
| `℘ ⬆+` | Transfinite value addition with finite value |
| `℘ ⬆-` | Transfinite value subtraction with finite value |
| `℘ ⨅∞` | Fractional part of Infinity |
| `℘ ±∅` | Sign/direction of Zero or Infinity is indeterminate |
| `℘ ⊥⊙` | Indeterminate Scalar → Circle conversion |
| `℘ ∩` | Clamp with non-ordered ambiguous values |
| `℘ ⌈` | Maximum of non-ordered ambiguous values |
| `℘ ⌊` | Minimum of non-ordered ambiguous values |
| `℘ +⬆` | Finite value addition with transfinite value |
| `℘ -⬆` | Finite value subtraction with transfinite value |
| `℘ ⬆/⬆` | Transfinite value division by transfinite value |
| `℘ ⬇/⬇` | Negligible value division by negligible value |
| `℘ ⬆%` | Transfinite numerator modulus |
| `℘ ⬆‰` | Transfinite numerator modulo |
| `℘ %↓` | Modulus with vanished period |
| `℘ ‰↓` | Modulo with vanished period |
| `℘ ↓%↓` | Vanished numerator modulus with vanished period |
| `℘ ↓‰↓` | Vanished numerator modulo with vanished period |
| `℘ %⬆` | Modulus with transfinite period (signless or mismatched signs) |
| `℘ ‰⬆` | Modulo with transfinite period (signless or mismatched signs) |
| `℘ ⬆%⬆` | Transfinite numerator modulus with transfinite period |
| `℘ ⬆‰⬆` | Transfinite numerator modulo with transfinite period |
| `℘ &` | Logical AND with escaped value |
| `℘ \|` | Logical OR with escaped value |
| `℘ ⊻` | Logical XOR with escaped value |
| `℘ ⬇×⬆` | Negligible value multiplication with transfinite value |
| `℘ ⬆×⬇` | Transfinite value multiplication with negligible value |
| `℘ ⬆^` | Transfinite value raised to power |
| `℘ ↓^` | Vanished value raised to power |
| `℘ ^⬆` | Value raised to transfinite power |
| `℘ ^↓` | Value raised to vanished power |
| `℘ -^` | Negative value raised to irrational power |
| `℘ @1` | Logarithm base One |
| `℘ √-` | Square root of negative value |
| `℘ √↑` | Square root of transfinite value |
| `℘ √↓` | Square root of vanished value |
| `℘ ⬆@` | Logarithm of transfinite value |
| `℘ ⬇@` | Logarithm of negligible value |
| `℘ @⬆` | Logarithm with transfinite base |
| `℘ @⬇` | Logarithm with negligible base |
| `℘ -@` | Logarithm of negative value |
| `℘ @-` | Logarithm with negative base |
| `℘ s` | Sine of value with imprecise period position |
| `℘ c` | Cosine of value with imprecise period position |
| `℘ S` | Arcsine of value outside domain [-1,1] |
| `℘ C` | Arccosine of value outside domain [-1,1] |
| `℘ t` | Tangent of value with imprecise period position |
| `℘` | General undefined or unimplemented and extensions |

These undefined states propagate thru operations, preserving the first cause of the undefined condition.

## Constant-Time Types

`CtScalar` and `CtCircle` are for arithmetic on secrets. One holds the same bits as its `Scalar` or `Circle` and every operation returns the same bits; what differs is that each operation runs the same instructions whatever its operands are, of any class, so its timing and its path thru the code say nothing about the values.

```rust
use spirix::{CtScalar, CtScalarF6E4, ScalarF6E4};

let key = CtScalarF6E4::new(ScalarF6E4::from(3_i32));   // into constant-time handling
let scaled = key * CtScalarF6E4::from(7_i32) + CtScalarF6E4::ONE;
let smaller = CtScalar::select(key.ct_lt(scaled), key, scaled); // a choice without a branch
assert!(scaled.expose() == 22_i32);                    // and out of it, where that is allowed
assert!(smaller.expose() == 3_i32);
```

The type is the boundary. `new` (or `From`) takes a value in and `expose` takes it out, and both are visible where they happen. Comparisons answer with a `CtMask`, which `select` uses to choose between values; a `bool` comes only from `CtMask::expose`. `Debug` prints no part of a value, and there is no `Display`.

Covered, for a fraction and an exponent of 64 bits or fewer (`CtScalarF3E3`…`CtScalarF6E6`, `CtCircleF3E3`…`CtCircleF6E6`):

- `CtScalar`: `+`, `-`, `*`, `/`, unary `-`, `square`, `sqrt`, `floor`, `ceil`, `round`, `ct_eq`, `ct_lt`, `ct_gt`, `ct_le`, `ct_ge`, `ct_unordered`, `select`, and conversion from and to every primitive integer.
- `CtCircle`: `+`, `-`, `*`, `/` and unary `-` with another `CtCircle`, and `select`.

Everything else is not a method of these types, so reaching for it on a secret is a compile error: the transcendental functions, `min`/`max`/`clamp`/`frac`, the IEEE float conversions, operations mixing a Circle with a Scalar, and the other Circle functions. The rungs with a 128-bit or wider field have no constant-time types at all.

It costs: on `F6E4`, about 2× for add, 3× for multiply and 6× for divide against the ordinary operators.

What stands behind the claim: `tests/constant_time.rs` holds these types to the ordinary ones bit for bit, and `tools/ct_check` (in the repository, not the published crate) compiles each covered operation for x86-64, macOS arm64 and Android arm64 and fails on a conditional branch, a hardware divide or a call out of the checked code. That is a check of one compiler's output, not a proof and not an audit; these types have had no independent review.

## Cargo Features

```toml
[dependencies]
spirix = "0.3.0"
```

The crate is `no_std`. Three features:

| Feature | Default | What it gates |
|---------|---------|---------------|
| `alloc` | yes | `Display` and `Debug` formatting, and the experimental `spirix::tensor` module |
| `rand` | yes | `random()` and `random_gauss()` on Scalar and Circle |
| `prime` | no | `Scalar::is_prime()` |

## Basic Usage Examples

### Creating Scalar Values

```rust
use spirix::{Scalar, ScalarF5E3};

// Create a Scalar with explicitly specified type parameters
let a = Scalar::<i32, i8>::from(42);

// Create a Scalar using a type alias
let b = ScalarF5E3::from(3.14159);

// Convert from Rust literals
let c: ScalarF5E3 = 2.71828.into();

// Create from constants
let pi = ScalarF5E3::PI;
let e = ScalarF5E3::E;
```

### Arithmetic Operations

```rust
use spirix::{Scalar, ScalarF6E4};

let a = ScalarF6E4::from(7);
let b = ScalarF6E4::from(3);

// Basic operations
let sum = a + b;        // 10
let difference = a - b; // 4
let product = a * b;    // 21
let quotient = a / b;   // 2.33333...

// Transcendental functions
let sin_a = a.sin();
let exp_b = b.exp();    // e^3
let log_ab = (a * b).ln(); // ln(21)
```

### Working with Complex Numbers

```rust
use spirix::{Circle, CircleF5E3};

// Create a complex number (real, imaginary)
let z = CircleF5E3::from((3.0, 4.0)); // 3 + 4i

// Access components
let real = z.r();      // 3.0
let imag = z.i();      // 4.0

// Complex arithmetic
let w = CircleF5E3::from((1.0, -2.0)); // 1 - 2i
let sum = z + w;      // 4 + 2i
let product = z * w;  // 11 - 2i

// Circle constants
let i = CircleF5E3::POS_I;  // 0 + 1i
let two_pi_i = CircleF5E3::TAU * i; // 0 + 2πi

// Complex-specific operations
let conj = z.conjugate();  // 3 - 4i
let mag = z.magnitude();   // 5
```

### Handling Special Values

```rust
use spirix::{Scalar, ScalarF5E3};

// Create escaped values
let huge = ScalarF5E3::MAX * 2_i8;
assert!(huge.exploded());
assert!(huge.is_positive());

let tiny = ScalarF5E3::MIN_POS / 42_i8;
assert!(tiny.vanished());
assert!(tiny.is_positive());

// Operations with escaped values
let still_exploded = huge * 3;  // Still exploded
let neg_huge = huge * -1;       // Negative exploded
let zero_like = huge * 0;       // Actual zero

// Division by Zero is Infinity
let div_by_zero = ScalarF5E3::ONE / 0_i8;
assert!(div_by_zero.is_infinite());

// Undefined states
let value = ScalarF5E3::ZERO / 0_i8; // 0/0
assert!(value.is_undefined());

// Checking value state
if value.is_normal() {
    // Process normal value
} else if value.vanished() {
    // Handle vanished value
} else if value.exploded() {
    // Handle exploded value
} else if value.is_undefined() {
    // Handle undefined state
} else if value.is_zero() {
    // Handle zero value
}
```

## Performance Considerations

Spirix's design emphasizes efficiency in several ways:

1. **Reduced branching**: The two's complement representation eliminates most sign-specific code paths, resulting in fewer branches and more predictable execution.

2. **Efficient state detection**: The normalization level system allows quick determination of value state without extensive testing.

3. **Branchless algorithms**: Many operations can be implemented with few or no conditional branches, making them ideal for SIMD processing.

4. **Parametric sizing**: The ability to choose fraction and exponent sizes allows applications to optimize for their specific precision and range needs without unnecessary overhead.

For maximum performance:

- Choose the smallest fraction and exponent sizes that meet your requirements
- Prefer Scalar over Circle when complex numbers aren't needed

## Comparing with Traditional Floating-Point

Spirix differs from traditional floating-point implementations in several key ways:

| Feature | Traditional FP | Spirix |
|---------|----------------|--------|
| Sign representation | Separate sign bit | Two's complement thruout |
| Number line | Discontinuous at zero | Continuous thru entire range |
| Special values | Positive/negative infinity, NaN | Exploded, vanished, and specific undefined states |
| Denormal numbers | Gradual precision loss | Vanished values with sign preservation |
| Error information | Single NaN value | Multiple specific undefined states |
| Bit manipulation | Requires int conversion | Directly supported with alignment |
| Complex support | Separate real/imaginary | Unified Circle type with shared exponent |
| Precision/range | Fixed configurations | Independently configurable |

## Mathematical Identity Preservation

Spirix maintains fundamental mathematical identities that IEEE-754 violates:

### Additive Identity: a - a = 0
Both IEEE-754 and Spirix preserve this identity:

```rust
let normal_ieee = 5.;
assert!(normal_ieee - normal_ieee == 0.);

let normal_scalar : ScalarF6E5 = 5.into();
assert!(normal_scalar - normal_scalar == 0);
```

### Multiplicative Identity: a × b = 0 iff a | b = 0
IEEE-754 violates this fundamental property, while Spirix preserves it:

```rust
let tiny_ieee = f64::MIN_POSITIVE * f64::MIN_POSITIVE;  // Underflows to 0
assert!(tiny_ieee == 0.);

let tiny_scalar = ScalarF7E5::MIN_POS.square(); // Returns a vanished scalar, not Zero
assert!(!tiny_scalar.is_zero());
```

These differences make Spirix particularly well-suited for:
- Applications requiring strict error tracking
- Computations with complex numbers
- Algorithms needing bit-level floating-point manipulation
- Systems with custom precision/range requirements

## FPGA Implementation

Spirix includes a complete hardware implementation in plain Verilog targeting the Lattice ECP5-25F. The design is a 21-operation register-machine ALU with an 8x128-bit register file, 18-bit instructions, and runtime-selectable precision (8/16/32/64-bit fraction and exponent).

### Silicon-Verified Performance (Colorlight 5A-75B, ECP5-25F speed-6)

| Operation | Module | Fmax | LUT4 | DSP | Latency |
|-----------|--------|------|------|-----|---------|
| NEG/ABS/SIGN/SHL/SHR | basic | 231 MHz | 3,900 | 0 | 1 clk |
| MIN/MAX | minmax | 208 MHz | 2,127 | 0 | 1 clk |
| ADD/SUB/AND/OR/XOR | addbit_pipe | 188 MHz | 6,687 | 0 | 3 clk |
| FLOOR/CEIL/ROUND | round | 235 MHz | 2,194 | 0 | 1 clk |
| FRAC | micro-op | — | 0 | 0 | 1\|3 clk |
| MUL | multiply_pipe | 170 MHz | ~2,666 | 0 | 3 clk |
| DIV/SQRT/MOD | divmodsqrt | 188 MHz | 5,433 | 0 | FRAC+2..5 |
| RNG | random | 800+ MHz | ~487 | 0 | 4 clk |

Full core standalone: 15,820 LUT4, 16 DSP18, 96 DPR16x4.

All Fmax numbers are measured on real silicon using a CE-gated self-test protocol, not static timing estimates. Consistent 2-2.5x margin over nextpnr estimates observed across all modules.

### Spirix vs HardFloat vs FPnew (IEEE 754 Binary32)

Single-width IEEE f32 comparison on ECP5 (Yosys synth_ecp5, -nowidelut):

| Op | Spirix LUT4 | Spirix Fmax | HardFloat LUT4 | HardFloat Fmax | FPnew LUT4 | FPnew Fmax |
|----|-------------|-------------|-----------------|----------------|------------|------------|
| Add | 842 | 95 MHz | 1,050 | 88 MHz | 825 | 74 MHz |
| Mul | 227 (4 DSP) | 115 MHz | 786 (4 DSP) | 65 MHz | 574 (0 DSP) | 74 MHz |
| FMA | 1,472 (3 DSP) | 63 MHz | 2,057 (4 DSP) | 47 MHz | 2,850 (0 DSP) | 25 MHz |

Spirix wins silicon Fmax on every operation.

### Multi-Width Comparison

HardFloat cannot do runtime-selectable width; each IEEE precision requires a separate instantiation. A comparable multi-width HardFloat unit covering binary16/32/64/128 requires 4 parallel instances:

| Op | HardFloat (4 instances) | Spirix (1 datapath) |
|----|-------------------------|---------------------|
| Add | 10,106 LUT4 | ~6,700 LUT4 |
| Mul | 9,243 LUT4 | ~2,666 LUT4 (16 DSP) |
| Div/Sqrt | 9,240 LUT4 | 5,433 LUT4 |
| **Total** | **28,589 LUT4** | **~14,799 LUT4** |

Spirix is ~48% smaller with a single datapath handling 16 width combinations (4 frac x 4 exp) vs HardFloat's 4 fixed IEEE widths. Spirix also includes 15 additional operations HardFloat lacks (NEG, ABS, SIGN, SHL, SHR, MIN, MAX, AND, OR, XOR, FLOOR, CEIL, ROUND, FRAC, MOD) and a hardware TRNG.

See [fpga/cores/minimal/README.md](fpga/cores/minimal/README.md) for full architecture details.

## GPU Compute Kernels

Spirix provides production-ready GPU kernels for batch ScalarF4E4 operations via HIP (AMD) with a cross-platform WebGPU port.

### Performance (AMD RX 6800, 60 CUs)

| Operation | Thruput | Instructions | VGPRs | vs f32 |
|-----------|------------|--------------|-------|--------|
| Addition | 27.22 GOPS | 56 | 10 | 0.69x |
| Subtraction | ~27 GOPS | 56 | 10 | 0.69x |
| Multiplication | 6.96 GOPS | 56 | 10 | 0.18x |
| Division | **19.51 GOPS** | 93 | 12 | **2.24x faster** |
| Square Root | 13.25 GOPS | 102 | 16 | 0.33x |

Division outperforms multiply despite more instructions: Newton-Raphson iterations provide instruction-level parallelism that hides memory latency.

### WebGPU Cross-Platform

The HIP kernels port trivially to WGSL because Spirix already uses 32-bit integer arithmetic thruout. Performance: 85-87% of native HIP across all operations. Runs on any GPU (AMD, NVIDIA, Intel, Apple) via browser.

See [gpu/README.md](gpu/README.md) for kernel details, benchmarks, and API usage.

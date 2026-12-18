# Changelog

All notable changes to Spirix are documented here.

## [Unreleased]

## [0.3.0] - 2026-12-17

### Added
- `CtScalar` and `CtCircle`: types for arithmetic on secrets. One holds the same bits as its `Scalar` or `Circle`, every operation on it returns the same bits, and every operation runs the same instructions whatever its operands are, of any class. A value goes in with `new` or `From` and comes out with `expose`; comparisons answer with a `CtMask`, which `select` uses to choose between values without a branch; `Debug` prints no part of a value. For a fraction and an exponent of 64 bits or fewer (`CtField`; aliases `CtScalarF3E3`…`CtScalarF6E6` and `CtCircleF3E3`…`CtCircleF6E6`). `CtScalar` has `+`, `-`, `*`, `/`, unary `-`, `square`, `sqrt`, `floor`, `ceil`, `round`, `ct_eq`, `ct_lt`, `ct_gt`, `ct_le`, `ct_ge`, `ct_unordered`, `select` and conversion from and to every primitive integer; `CtCircle` has `+`, `-`, `*`, `/` and unary `-` with another `CtCircle`, and `select`. Nothing else is a method of these types, so an operation with no constant-time kernel is a compile error on a secret: the transcendental functions, `min`/`max`/`clamp`/`frac`, the IEEE float conversions, operations mixing a Circle with a Scalar, the other Circle functions, and every rung with a 128-bit or wider field. `Scalar` and `Circle` are unchanged and as fast as they were. `tests/constant_time.rs` holds the new types to the ordinary ones bit for bit; `tools/ct_check` compiles each operation for x86-64, macOS arm64 and Android arm64 and fails on a conditional branch, a hardware divide or a call out of the checked code in any of them. That is a check of one compiler's output, not a proof, and the types have had no independent review.

## [0.2.2] - 2026-12-16

### Fixed
- A normal Circle on the real axis raised to a normal integer at or past `2^(FRAC + EXP)` resolves by dominance where it returned `℘^⬆`. 0.2.1 covered an exploded exponent; on a wide exponent the tower `2^(2^(2^(2^(2^2))))` never meets one, because its fourth level `2^65536` is still a normal number there (`E6`, `E7`), and an integer too large to square thru, so Circle `pow` gave up on the angle. A base on the real axis has no angle to lose (θ is 0 or π and an integer that large is even), so the result is on the positive real axis with the Scalar integer power's magnitude: exploded, vanished, or one for a base of magnitude one. In Circle^Scalar and Circle^Circle. A base off the real axis is `℘^⬆` as before (tests/power_exploded_exponent.rs, the towers on `F6E6`, `F7E7` and `F9E6`).

## [0.2.1] - 2026-12-16

### Fixed
- A normal positive base raised to an exploded exponent resolves by dominance where it returned `℘^⬆`: above one to `+↑` explodes, below one vanishes, a negative exponent swaps them, and one stays one. So the tower `2^(2^(2^(2^(2^2))))` ends exploded, the same value repeated multiplication reaches. In all four powers (Scalar^Scalar, Circle^Scalar, Circle^Circle, Scalar^Circle); for a Circle only where no angle is involved (base on the positive real axis, exponent on the real axis), and the result is on the positive real axis. A negative base, a base off the real axis and an exploded exponent off the real axis are `℘^⬆` as before (tests/power_exploded_exponent.rs). Dominance is held to the range boundary: the base raised to the largest normal of the exponent's sign must already be out of range, which fails only on `F7E3` for a base within a few last places of one, and that gives `℘^⬆`.
- `exp` and `powb` of an exploded value leave the range on the matching side: `exp(+↑) = +↑` (was `℘^⬆`) and `exp(-↑) = +↓` (was exactly `0`). A Circle on the real axis does the same and lands on the positive real axis; off the real axis the angle is unknowable and it is `℘^⬆` (Re > 0) or `0` (Re < 0) as before.
- `exp` of a normal value whose integer part has no set bit within the fraction's width returned `1`: `exp` of the largest normal on every type, and in-range cases such as `exp(2^20)` on `F3E7`. The integer part's bits are now walked until none remain, in at most `exponent_bits + 1` steps.

## [0.2.0] - 2026-12-15

### Added
- Fractions past `i128`: rungs `F8` (256 bits), `F9`, `FA`, `FB` and `FC` (4096 bits), each with exponent widths `E4`–`E7`, as `ScalarF8E4`…`ScalarFCE7` and `CircleF8E4`…`CircleFCE7`. They do not pair with `E3`: an exponent has to be able to count its own fraction's bits, and 256 does not fit an `i8`. A fraction is a fixed array of 64-bit limbs in two's complement (`Int<L>`, with `F8`…`FC` as its aliases): `Copy`, no allocation, `no_std`. Every operator, function, class, conversion and constant of the primitive rungs is there, and results floor at the type's width, so an operation done one rung up and narrowed gives the same bits (tests/wide_rungs.rs holds each rung to the one above).
- Constants for those rungs are computed to 4096 bits by `tools/gen_constants` (MPFR, not part of the published crate) and checked in as `src/constants/wide_table.rs`.
- `core::limbs`: the limb kernel the wide rungs run on (add, subtract, shifts, compare, schoolbook multiply, Knuth division), over plain `[u64]` slices.

### Fixed
- Scalar `+` and `-` dropped the smaller operand outright once the exponents were FRAC − 1 or more apart, so `ONE - POS_NORMAL_EPSILON` was `ONE`, and so was `ONE` minus anything smaller. The sum is now the floored exact sum at every gap, as it already was below that one: a positive operand past the last place leaves the larger one as it is, and a negative one takes it to the value just below. `ONE + POS_NORMAL_EPSILON` is `ONE`; `ONE - POS_NORMAL_EPSILON` is the value below `ONE`. An operation done one rung up and narrowed now gives the same bits for every pair of operands, not only close ones. The AVX2 subtract kernel sends lanes that far apart to the scalar operator.
- Circle `+` and `-` (and the Circle-with-Scalar mixes) dropped the smaller operand once the exponents were FRAC or more apart. Each component is now floored at every gap, as Scalar sums are, and a Circle sum done one rung up and narrowed gives the same bits.
- The Scalar-with-Circle sums (`circle + scalar`, `scalar + circle`, `circle - scalar`, `scalar - circle`) rounded the Scalar to a Circle component's width before adding, losing its last bit: about one result in eight was a last-place unit off the floor of the exact sum (more after cancellation), and `circle - scalar` could land above it. The sum is now formed in half the Circle's unit, with every bit of the Scalar, and floored once.
- `ScalarF7E3::POS_NORMAL_EPSILON` and `NEG_NORMAL_EPSILON`, and `CircleF7E3::NEG_NORMAL_EPSILON`, sit one binade below where an 8-bit exponent stops, and their exponents wrapped: the positive one read as exploded and the negative one as a normal number near -2^127. They are now the vanished value of their sign. `F7E3` is the one pairing whose fraction is as wide as its exponent's range; tests/narrow_exponent.rs holds each of its operations to the same operation at `E6`.
- Scalar and Circle `+`, `-`, `%`, the bitwise operators and `Circle::from((Scalar, Scalar))` carry counts measured in fraction bits (an exponent gap, a normalization shift) as a count or in the exponent's double width, where before they went thru the exponent type. No result changes on an existing pairing.

### Changed
- **Breaking:** `Integer` no longer has num-traits supertraits. It is a Spirix-owned trait (with `FullInt` and `Cast` beside it) that the five primitive fraction types and `Int<L>` implement. Generic code over `Scalar<F, E>` writes `F: Integer, E: Integer` and nothing else; the long `AsPrimitive` where-clauses are gone from every impl. Code that named concrete types (`ScalarF5E3`, …) is unaffected.
- The 256-bit intermediate behind `F7` is the in-crate `Int<4>`; the `i256` dependency is removed.
- `sqrt` and `ln` at `F7` now run on the same generic path as every other rung.

## [0.1.4] - 2026-12-08

### Fixed
- `pow` with an integer exponent whose magnitude reaches 2^(FRAC + EXP) no longer runs its squaring loop once per bit of the exponent's value (2^31 iterations at F5E5, effectively endless at F6E6 and F7E7). At that size the exponent is even and the result escapes for every base whose magnitude is not 1, so it resolves by dominance, as the -2^MAX_EXP case already did; Circle `pow` returns its transfinite-power undefined there. Below the cutoff the loop runs at most FRAC + EXP + 1 times.
- `Display` of a normal Circle within FRAC of the exponent floor never returned: its components came back as vanished Scalar views and the fixed-notation digit loop had no end. Such a Circle now formats one exponent width up (value and digit count unchanged); at the widest exponent each component prints as a vanished Scalar.

## [0.1.3] - 2026-10-20

### Added
- `Display` for Scalar takes the alternate flag: `{:#}` emits each digit N as the codepoint U+0010 + N instead of ASCII, for a consumer whose font draws its own numerals there. Bases 2 to 16 only; above that the flag is ignored. `{:#?}` (coloured Debug) is unchanged.

### Fixed
- Circle `<<`, `>>`, `<<=`, `>>=` still used the pre-AMBIG=0 sign-flip overflow tests, getting about half of all (exponent, shift) pairs wrong since 0.1.0: crossing 1.0 upward exploded (0.75 << 1), landing at or below [1, 2) from above vanished (3 >> 1, and x >> 0 for x in [1, 2)), and real overflow/underflow past the cycle edge wrapped silently to the far end of the range (2^126 << 3 gave 2^-127). Now mirrors the Scalar shift: cycle-widened position compared against the widened bounds, escapes keep the phase (exploded = fractions as-is, vanished = fractions >> 1). Scalar shifts were unaffected. Exhaustive regression sweep in `tests/shift_sweep.rs`.
- Circle add/sub (all six Circle/Scalar mixes) had no underflow check: near-cancellation at the bottom of the exponent range wrapped the exponent around the cycle, returning a normal value near 2^123 (or exploded) where the result should vanish. One shared bounds-checked tail now serves all six.
- Circle negate/conjugate vanished one binade early at the bottom of the range (`-x` at stored exponent 2), and an all-ones component renormalized one binade too far, halving the value.
- Circle AND/OR/XOR vanished one binade early (underflow test copied from Scalar, whose result exponent is one lower).
- Scalar `sin`/`cos`/`tan` of `MIN` returned 0/1/0: the exploded `|MIN|` was read as tiny. Now undefined, like `MAX`.
- `is_contiguous` rejected -1 (and every negative power of two at the low end) and accepted -2^FRAC and exploded values. Now a bounds check against `MIN_CONTIGUOUS`/`MAX_CONTIGUOUS`.
- Circle `MAX_CONTIGUOUS`/`MIN_CONTIGUOUS` scaled with twice the exponent width instead of the fraction width, right only when FRAC = 2*EXP (`CircleF5E3::MAX_CONTIGUOUS` was 32767.99, now 2^31-2).
- `{:#?}` exponent colours were swapped (integer binades showed the fractional colour).
- Circle OR against a far-smaller operand with a negative component ran `Scalar::normalize` on the other component, flipping its sign: (1 + 0.0156i) | tiny gave (-4.8e-7, -0.0156).
- Circle cross-width conversion (`CircleF5E4::from(&CircleF4E3)` and back) still used the old signed exponent encoding: ONE widened to about 4e9825, ZERO widened to a non-zero, narrowing 1000.0 gave 0.9765.
- `Circle::from((Scalar, Scalar))` misaligned components 128 or more binades apart: (2^64, 2^-64) gave (2^-64, 2^-64).
- Circle from an escaped Scalar (and so from out-of-range f64/f32) dropped the escape one class: `CircleF4E3::from(1e300)` was vanished, `from(1e-300)` undefined.
- Scalar narrowing (e.g. E4 to E3) out of range produced the wrong escape class or ZERO (-2^200 became ZERO); it now explodes/vanishes with the sign and phase kept.
- `Scalar::from(-2^-127)` (f64 and f32) returned ZERO instead of -vanished; `ScalarF7E3::from(i128::MIN)` exploded instead of returning -2^127 exactly.
- `to_i*`/`to_u*` at exponent widths of 16 bits or more wrapped the shift: 1.5·2^-32767 converted to 3.
- Circle `magnitude`, `magnitude_squared`, `sqrt`, and `ln` squared at the stored exponent and went undefined above about 2^62 or below 2^-62 at E3 (`sqrt` of 2^64 was ℘√↑); they now factor the shared exponent out.
- `sinh` of a large negative argument returned the positive vanished arm (`sinh(-112)` was +vanished); `sinh` and `cosh` now follow sign(x)·exp(|x|)/2 when an arm escapes, and `cosh(±89)` no longer explodes early.
- Circle/Circle and Scalar/Circle division wrapped the wide intermediate when a quotient component reached about 2, flipping its sign (0.22% of random Circle/Circle cases); Circle/Scalar now canonicalizes a de-normalized numerator first.
- Circle % Circle built the period c²+d² and the cross products at the stored exponent, going undefined for |divisor| >= 2^64 or below 2^-64 at E3 (about half of a full-range sweep); it now works at the unit binade and adds the exponent back with bounds checks.
- `frac` of a tiny negative returned exactly 1.0, outside [0, 1).
- SIMD `scalar_subtract_batch` under AVX2 wrote its results into a temporary copy and returned the output untouched, and the AVX2 kernel used the old signed exponent compare with no normalization. The kernel now matches the scalar operator bit for bit (falling back per lane for escapes), and AVX2 is detected at runtime instead of only at compile time.

### Changed
- Scalar division floors its quotient, as the README documents, instead of truncating toward zero: inexact negative quotients are one unit lower than before. This also fixes reciprocals that truncated onto the unrepresentable -2^-127 and vanished.
- Circle `sqrt` uses the cancellation-free form (Im / (2 × larger root)), so low bits change for most inputs; the minor component of near-real roots was losing about 2^-10 of |root|.
- Out-of-range f64/f32 conversions keep the mantissa as escape phase instead of the canonical ±1 pattern.

### Deprecated
- `Scalar::normalize` is now a no-op: under N0 every bit pattern at a normal exponent is already canonical, and the old body corrupted values (1.5 became -0.5).

## [0.1.2] - 2026-08-29

No library change: the version number only.

## [0.1.1] - 2026-07-04

### Fixed
- Shift and overflow panics in consumers' debug builds (overflow checks were masked in spirix's own profiles): square()'s exploded branch panicked thru pow → exp on boundary-adjacent significands, round()'s banker's tie at ±0.5, Circle construction from Scalars at E7 widths, and every escaped-path normalization shift. Wide shift primitives are now total (negative counts flip direction, counts past the width saturate to the mathematical limit); dev builds now run with overflow checks on so this class stays caught.
- The crates.io package no longer ships the patent/ and paper/ directories (also brought it under the upload size limit).

## [0.1.0] - 2026-07-03

First production-track release. Breaking change from the 0.0.x series.

### Changed (breaking)
- **New Scalar binary representation**: implicit sign bit for normal numbers (one extra bit of precision at every width) and the AMBIG=0 exponent convention. Stored 0.0.x values are not compatible. Circles remain unchanged.
- **Strict equality and ordering**: undefined, infinity, exploded, and vanished never compare equal to anything, including themselves. Escaped values order against normals where the answer is knowable; `partial_cmp` returns `None` for unordered pairs. Bit identity is available thru the pub `fraction`/`exponent` fields.
- Integer casts (`to_i32()` etc.) floor rather than truncate, matching Spirix's floor-based frac/division/modulus.
- Tensor/NN demo re-exports removed from the crate root; reach them via `spirix::tensor::`. `IntoScalars` is now re-exported at the root.

### Fixed
- `exp()`/`pow()` leaked wrong finite values instead of escaping past the exponent range (three distinct boundary bugs).
- `atan` computed the wrong continued fraction (missing k² numerators); now matches f64 to full precision. `atan2` inherited the fix, plus its own `is_negligible` sign bug on -2^k boundary values.
- Two-arg `log` resolves transfinite limits (log(0) = log(∞) = ∞, log base 0 = log base ∞ = 0) with correct value-vs-base undefined tags.
- `pow`: zero base resolves by exponent sign (0^+ = 0, 0^− = ∞); infinite base by pure sign dominance (∞^0.5 was returning zero); escaped bases resolve thru the multiply chain for integer exponents (class, parity sign, and phase all survive, so x^1 ≡ x) and by dominance for non-integer |p| > 1.
- Escaped-value phase (significand) now survives multiplication with the correct two's-complement sign convention; Circle orientation is preserved thru multiply, negate, conjugate, reciprocal, division, and integer/rotated powers.
- Circle: `Into<Complex<f64>>`/`<f32>` read every normal value at exactly half; sqrt's half-angle rounding could poison pure-real inputs with ℘√-; division wrapped the sign at the two's-complement fraction boundary and panicked on de-normalized operand pairs; pow/exp/ln/sqrt edge blocks resolved and correctly tagged.
- Circle classification is now a total partition: vanished/zero/infinite gained the ambiguous-exponent gate, and undefined catches every remaining AMBIG pattern.
- Two hangs found by fuzzing: `integer_power` spun forever on n = -2^MAX_EXP, and modulus used O(exp_diff) chunked reduction (effectively infinite at wide exponent widths; now modular exponentiation).

### Added
- Truth-table tests for every operation's class edges, both types, including escaped-orientation angle assertions.
- Numeric-reference suites: Scalar ops vs the IEEE f64 oracle over a shared value set; Circle ops vs `num_complex::Complex<f64>`; Scalar↔Circle real-axis consistency.
- Conversion reference: IEEE specials both directions, subnormal handling by width, integer-cast semantics, bit-exact f32 round-trip sweep.
- No-panic fuzz: every op total over raw bit patterns (exhaustive at F3E3 unary), including non-canonical patterns constructible thru the pub fields.
- `random()` statistical tests: class safety, [-1, +1) endpoints, per-binade occupancy (proper fraction extension).
- Circle `is_exploded()`/`is_vanished()` aliases for predicate-family parity with Scalar.

### Versions 0.0.8 thru 0.0.12
Final iterations of the old representation format; changes rolled into the 0.1.0 notes above.

## [0.0.7] - 2026-02-18

### Added
- **Tensor module** (`tensor`): Generic multi-dimensional array type `Tensor<T>` with element-wise arithmetic, `matmul`, `transpose`, `relu`, `scale`, and neural network primitives (`Linear`, `SimpleNet`, `SGD`, `mse_loss`, autodiff/backprop functions).
- **SIMD module** (`simd`): Architecture-dispatched `scalar_subtract_batch` with x86_64 AVX2/SSE4.2 and aarch64 NEON paths. Note: AVX2 normalization is in-progress; the function currently falls back to scalar arithmetic on paths where SIMD normalization is incomplete.
- **LUT module** (`lut`): Compile-time `SQRT_LUT` lookup table for Newton-Raphson square root seeding.
- **Statistics module**: `Scalar::sigmoid(x)` — logistic sigmoid function σ(x) = 1 / (1 + e^(-x)).
- `Scalar::sqrt_newton` — Newton-Raphson square root with LUT-seeded initial guess. Fixed termination condition (`new_y == y` instead of `new_y >= y`) to avoid oscillation-induced infinite loops.
- `Scalar::scalar_divide_scalar_newton` — LUT-seeded Newton-Raphson reciprocal division for 8–128-bit fraction widths.
- `Scalar::normalize` — previously `pub(crate)`, now fully public.

### Fixed
- Scalar-to-integer conversion: off-by-one in right-shift amount (`wrapping_add(1)` removed), correcting conversion of larger scalars to primitive integers.
- `format_circle` and `format_scalar`: missing closing `⦈`/`⦊` bracket on the zero branch of escaped values.
- `sqrt` Newton-Raphson termination: oscillation-induced infinite loop fixed.

### Documentation
- Extensive rustdoc added to `formatting/scalar.rs`, `formatting/circle.rs`, `formatting/colours.rs`, and `formatting/mod.rs`.
- README: added arithmetic truth tables for `+`, `−`, `×`, `÷` across all value states (normal, exploded, vanished, infinity, undefined).

## [0.0.6] - 2024 (initial public release-ish)

Initial release with core `Scalar<F, E>` and `Circle<F, E>` types, arithmetic, trigonometry, bitwise, comparison, modular arithmetic, and transcendental functions.

Prior versions were fixing cargo publish glitches
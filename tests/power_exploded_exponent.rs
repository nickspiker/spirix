//! A normal base raised to an exploded exponent.
//!
//! The base has a known magnitude and the exponent a known sign, so wherever the result has no angle to lose it resolves by dominance: above one to a positive power explodes, below one vanishes, and a negative power swaps them. The reported case is the tower 2^(2^(2^(2^(2^2)))), whose fourth level leaves the range and whose fifth came back undefined.

use spirix::*;

macro_rules! tower {
    ($test:ident, $S:ty, $C:ty) => {
        #[test]
        fn $test() {
            let two_s = <$S>::from(2);
            let two_c = <$C>::from(2);
            let mut s = two_s;
            let mut c = two_c;
            let mut cc = two_c;
            let mut sc = two_c;
            let mut left = false;
            for _ in 0..(1 << 3) {
                s = two_s.pow(s);
                c = two_c.pow(s);
                cc = two_c.pow(cc);
                sc = Power::pow(&two_s, sc);
                left |= s.exploded();
                assert!(s.is_normal() || s.exploded(), "Scalar tower: {s:?}");
                assert!(c.is_normal() || c.exploded(), "Circle^Scalar tower: {c:?}");
                assert!(cc.is_normal() || cc.exploded(), "Circle^Circle tower: {cc:?}");
                assert!(sc.is_normal() || sc.exploded(), "Scalar^Circle tower: {sc:?}");
            }
            assert!(left, "the tower never left the range");
            assert!(s.exploded() && s.is_positive());
            for z in [c, cc, sc] {
                assert!(z.exploded());
                assert!(z.r().is_positive() && z.i().is_zero(), "off the positive real axis: {z:?}");
            }
        }
    };
}

tower!(tower_f5e3, ScalarF5E3, CircleF5E3);
tower!(tower_f6e4, ScalarF6E4, CircleF6E4);
tower!(tower_f7e3, ScalarF7E3, CircleF7E3);
tower!(tower_f8e4, ScalarF8E4, CircleF8E4);
// Wide exponents: 2^65536 is still normal here, and an integer too large to square thru, so the fifth level is a normal base to a huge normal integer.
tower!(tower_f6e6, ScalarF6E6, CircleF6E6);
tower!(tower_f7e7, ScalarF7E7, CircleF7E7);
tower!(tower_f9e6, ScalarF9E6, CircleF9E6);

#[test]
fn dominance_follows_the_base_and_the_sign() {
    type S = ScalarF6E4;
    type C = CircleF6E4;
    let up = S::EXPLODED_POS;
    let down = S::EXPLODED_NEG;
    let big = S::from(3);
    let small = S::ONE / S::from(3);

    assert!(big.pow(up).exploded());
    assert!(big.pow(down).vanished());
    assert!(small.pow(up).vanished());
    assert!(small.pow(down).exploded());
    assert!(big.pow(up).is_positive() && small.pow(up).is_positive());
    assert!(S::ONE.pow(up) == S::ONE);

    assert!(C::from(big).pow(up).exploded());
    assert!(C::from(big).pow(down).vanished());
    assert!(C::from(small).pow(up).vanished());
    assert!(C::from(small).pow(down).exploded());
    assert!(C::ONE.pow(up) == C::ONE);

    // The same size reached by multiplication is the same value.
    let mut product = C::from(2);
    while product.is_normal() {
        product = product * product;
    }
    assert!(product.exploded());
    assert!(C::from(2).pow(up) == product || (C::from(2).pow(up).exploded() && product.exploded()));
}

#[test]
fn an_unknowable_angle_stays_undefined() {
    type S = ScalarF6E4;
    type C = CircleF6E4;
    let up = S::EXPLODED_POS;
    // A negative base needs the exponent's parity.
    assert!(S::from(-2).pow(up).is_undefined());
    assert!(C::from(-2).pow(up).is_undefined());
    // A base off the real axis rotates by p·θ.
    assert!(C::from((S::from(1), S::from(1))).pow(up).is_undefined());
    // An exploded exponent off the real axis rotates a real base by Im(w)·ln b.
    let mut w = C::from((S::from(2), S::from(2)));
    while w.is_normal() {
        w = w * w.magnitude();
    }
    assert!(w.exploded());
    assert!(C::from(2).pow(w).is_undefined());
    assert!(Power::pow(&S::from(2), w).is_undefined());
}

#[test]
fn exp_of_an_exploded_value_leaves_on_its_own_side() {
    type S = ScalarF6E4;
    type C = CircleF6E4;
    for f in [S::exp as fn(&S) -> S, S::powb] {
        let up = f(&S::EXPLODED_POS);
        let down = f(&S::EXPLODED_NEG);
        assert!(up.exploded() && up.is_positive());
        assert!(down.vanished() && down.is_positive());
    }
    // 2^↑ is the same value whichever way it is asked for.
    assert!(S::EXPLODED_POS.powb().exploded() && S::from(2).pow(S::EXPLODED_POS).exploded());
    assert!(S::EXPLODED_NEG.powb().vanished() && S::from(2).pow(S::EXPLODED_NEG).vanished());

    // A Circle on the real axis has no angle to lose.
    let mut east = C::from(2);
    while east.is_normal() {
        east = east * east;
    }
    let west = -east;
    assert!(east.exploded() && west.exploded());
    for (z, exploded) in [(east.exp(), true), (west.exp(), false)] {
        assert!(z.exploded() == exploded && z.vanished() != exploded, "{z:?}");
        assert!(z.r().is_positive() && z.i().is_zero(), "{z:?}");
    }
}

#[test]
fn dominance_is_held_to_the_range_boundary() {
    // F7E3 is the one type whose exponent cannot count its fraction: a base within a few last places of one, raised to a power just past the largest normal, is still in range, so the class is unknown.
    type S = ScalarF7E3;
    let near: S = S::ONE + (S::ONE >> 125isize);
    assert!(near > S::ONE && near.is_normal());
    assert!(near.pow(S::EXPLODED_POS).is_undefined());
    assert!(near.pow(S::EXPLODED_NEG).is_undefined());
    assert!(CircleF7E3::from(near).pow(S::EXPLODED_POS).is_undefined());
    // A base well clear of one is out of range at the boundary already.
    assert!(S::from(2).pow(S::EXPLODED_POS).exploded());
    assert!((S::ONE + (S::ONE >> 100isize)).pow(S::EXPLODED_POS).exploded());
    assert!((S::ONE - (S::ONE >> 100isize)).pow(S::EXPLODED_POS).vanished());
    // Every other pairing has the range: the closest base to one still leaves.
    let closest: ScalarF6E4 = ScalarF6E4::ONE + (ScalarF6E4::ONE >> 62isize);
    assert!(closest > ScalarF6E4::ONE);
    assert!(closest.pow(ScalarF6E4::EXPLODED_POS).exploded());
    assert!(closest.pow(ScalarF6E4::EXPLODED_NEG).vanished());
    let closest: ScalarF8E4 = ScalarF8E4::ONE + (ScalarF8E4::ONE >> 254isize);
    assert!(closest > ScalarF8E4::ONE);
    assert!(closest.pow(ScalarF8E4::EXPLODED_POS).exploded());
}

#[test]
fn exp_of_a_huge_normal_is_not_one() {
    // The integer part's set bits sit above the fraction's width: the old walk never met one and returned e^0.
    assert!(ScalarF6E4::MAX.exp().exploded());
    assert!(ScalarF6E4::MIN.exp().vanished());
    assert!(ScalarF6E4::MAX.powb().exploded());
    assert!(ScalarF6E4::MIN.powb().vanished());
    assert!(ScalarF7E7::MAX.exp().exploded());
    assert!(ScalarF7E7::MIN.exp().vanished());
    assert!(ScalarF8E7::MAX.exp().exploded());
    // In range on a wide exponent, with the set bit past a narrow fraction: e^(2^20) = (e^(2^19))².
    type S = ScalarF3E7;
    let half = (S::ONE << 19isize).exp();
    let whole = (S::ONE << 20isize).exp();
    assert!(half.is_normal() && whole.is_normal());
    assert!(whole > half && half > S::from(2));
    let ratio = whole / half.square();
    assert!(ratio > S::from(0.5) && ratio < S::from(2), "{ratio}");
}

/// A normal base on the real axis raised to a normal integer too large to square thru: no angle to lose, so the magnitude resolves by dominance onto the positive real axis; a base off the real axis stays undefined.
#[test]
fn a_real_base_to_a_huge_normal_integer_resolves() {
    type S = ScalarF6E6;
    type C = CircleF6E6;
    let n = S::from(2).pow(S::from(1 << 16));
    assert!(n.is_normal() && n.is_integer());
    let third = S::ONE / S::from(3);
    for (base, up) in [(S::from(2), true), (S::from(-2), true), (third, false), (-third, false)] {
        for (e, flip) in [(n, false), (-n, true)] {
            let z = C::from(base).pow(e);
            assert!(if up != flip { z.exploded() } else { z.vanished() }, "{base:?} to {e:?}: {z:?}");
            assert!(z.r().is_positive() && z.i().is_zero(), "off the positive real axis: {z:?}");
            let zz = C::from(base).pow(C::from(e));
            assert!(if up != flip { zz.exploded() } else { zz.vanished() }, "Circle exponent, {base:?} to {e:?}: {zz:?}");
        }
    }
    assert!(C::from(S::ONE).pow(n) == C::ONE);
    assert!(C::from(-S::ONE).pow(n) == C::ONE);
    assert!(C::from((S::from(2), S::from(1))).pow(n).is_undefined());
}

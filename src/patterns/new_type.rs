use std::fmt;
use std::ops::{Add, Div};

// --- Newtypes ---

// A newtype wraps one value in a distinct type: same runtime representation
// as the bare i64, but the compiler keeps units apart and lets us attach
// behavior to them.
#[derive(Clone, Copy)]
struct Metres(i64);

#[derive(Clone, Copy)]
struct Seconds(i64);

#[derive(Clone, Copy)]
struct MetresPerSecond(i64);

// Newtypes can enforce invariants at construction.
impl Seconds {
    fn new(value: i64) -> Option<Seconds> {
        if value > 0 {
            Some(Seconds(value))
        } else {
            None
        }
    }
}

// --- Behavior attached to the units ---

// Implementing a trait per newtype is repetitive; a macro is the classic
// answer to newtype boilerplate.
macro_rules! impl_display {
    ($newtype:ty, $unit:literal) => {
        impl fmt::Display for $newtype {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                write!(f, "{} {}", self.0, $unit)
            }
        }
    };
}

impl_display!(Metres, "m");
impl_display!(Seconds, "s");
impl_display!(MetresPerSecond, "m/s");

impl Add for Metres {
    type Output = Metres;

    fn add(self, other: Metres) -> Metres {
        Metres(self.0 + other.0)
    }
}

// Unit-correct arithmetic: dividing distance by time yields a third unit.
impl Div<Seconds> for Metres {
    type Output = MetresPerSecond;

    fn div(self, time: Seconds) -> MetresPerSecond {
        MetresPerSecond(self.0 / time.0)
    }
}

// --- Example usage ---

pub fn run() {
    let leg_one = Metres(60);
    let leg_two = Metres(40);
    let distance = leg_one + leg_two;

    let time = Seconds::new(10).expect("time must be positive");

    println!("Travelled {} in {}.", distance, time);
    println!("Speed: {}", distance / time);

    // Invalid unit math doesn't compile:
    // let nonsense = distance + time; // error: expected `Metres`, found `Seconds`
    // let speed = time / distance;    // error: cannot divide `Seconds` by `Metres`
    // let raw: i64 = distance.0 / 0;  // and Seconds::new(0) is `None`, so a
    //                                 // zero denominator can't reach the Div impl
}

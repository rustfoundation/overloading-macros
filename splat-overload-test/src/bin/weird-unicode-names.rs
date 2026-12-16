#![feature(splat, tuple_trait)]
#![allow(incomplete_features)]
#![allow(unused_braces)]
#![allow(uncommon_codepoints)]

use splat_overload::overload;

// Language without case
overload! {
    fn 农历新年(_年: i32) {}
    fn 农历新年(_年: Vec<i32>) {}
}

struct 农历;

overload! {
    impl 农历 {
        fn 新年(&self, _年: i32) {}
        fn 新年(&self, _年: Vec<i32>) {}
    }
}

// Language with positional case rules
overload! {
    fn ὀδυσσεύς(_ς: i32) {}
    fn ὀδυσσεύς(_ς: Vec<i32>) {}
}

struct Ὀδυ;

overload! {
    impl Ὀδυ {
        fn σσε(&self, _ύς: i32) {}
        fn σσε(&self, _ύς: Vec<i32>) {}
    }
}

fn main() {
    农历新年(42);
    农历新年(vec![42, 43, 44]);

    let n = 农历;
    n.新年(42);
    n.新年(vec![42, 43, 44]);

    ὀδυσσεύς(42);
    ὀδυσσεύς(vec![42, 43, 44]);

    let o = Ὀδυ;
    o.σσε(42);
    o.σσε(vec![42, 43, 44]);
}

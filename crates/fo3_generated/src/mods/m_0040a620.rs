pub fn g0040a620_fn_0(env: &mut Env, p: u32) -> bool {
    let mut r: bool = false;
    let mut __pc: u32 = 7;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return r;
    __pc = 0;
    }
    2 => {
    __pc = 1;
    }
    3 => {
    __pc = 1;
    }
    4 => {
    let __t1 = false;
    r = __t1;
    __pc = 3;
    }
    5 => {
    let __sw: i64 = ((env.fix::<u8>(p + 4) as i64) as i64);
    __pc = if __sw == ((1 as i64) as i64) { 4 } else if __sw == ((2 as i64) as i64) { 4 } else if __sw == ((4 as i64) as i64) { 4 } else if __sw == ((12 as i64) as i64) { 4 } else if __sw == ((15 as i64) as i64) { 4 } else if __sw == ((16 as i64) as i64) { 4 } else if __sw == ((17 as i64) as i64) { 4 } else if __sw == ((21 as i64) as i64) { 4 } else if __sw == ((41 as i64) as i64) { 4 } else if __sw == ((52 as i64) as i64) { 4 } else if __sw == ((64 as i64) as i64) { 4 } else if __sw == ((75 as i64) as i64) { 4 } else if __sw == ((82 as i64) as i64) { 4 } else if __sw == ((84 as i64) as i64) { 4 } else if __sw == ((85 as i64) as i64) { 4 } else if __sw == ((88 as i64) as i64) { 4 } else { 2 };
    }
    6 => {
    __pc = if (p != 0) { 5 } else { 1 };
    }
    7 => {
    r = true;
    __pc = 6;
    }
    _ => { break; }
    }
    }
    return false;
}

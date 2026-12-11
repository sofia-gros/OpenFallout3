pub fn g00434130_fn_0(env: &mut Env, arg: u32) -> i32 {
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return 1;
    __pc = 0;
    }
    2 => {
    return 2;
    __pc = 1;
    }
    3 => {
    return 3;
    __pc = 2;
    }
    4 => {
    let __sw: i64 = ((env.fix::<u8>(arg + 4) as i64) as i64);
    __pc = if __sw == ((42 as i64) as i64) { 3 } else if __sw == ((43 as i64) as i64) { 3 } else if __sw == ((24 as i64) as i64) { 2 } else if __sw == ((25 as i64) as i64) { 2 } else if __sw == ((26 as i64) as i64) { 2 } else if __sw == ((29 as i64) as i64) { 2 } else if __sw == ((31 as i64) as i64) { 2 } else if __sw == ((40 as i64) as i64) { 2 } else if __sw == ((41 as i64) as i64) { 2 } else if __sw == ((46 as i64) as i64) { 2 } else if __sw == ((47 as i64) as i64) { 2 } else if __sw == ((50 as i64) as i64) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0;
}

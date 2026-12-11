pub fn g00468ef0_fn_0(env: &mut Env, obj: u32) -> i32 {
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return 0;
    __pc = 0;
    }
    2 => {
    return 1;
    __pc = 1;
    }
    3 => {
    let __sw: i64 = ((env.fix::<i32>(obj + 28) as i64) as i64);
    __pc = if __sw == ((1 as i64) as i64) { 2 } else if __sw == ((2 as i64) as i64) { 2 } else if __sw == ((3 as i64) as i64) { 2 } else if __sw == ((4 as i64) as i64) { 2 } else if __sw == ((5 as i64) as i64) { 2 } else if __sw == ((6 as i64) as i64) { 2 } else if __sw == ((7 as i64) as i64) { 2 } else if __sw == ((8 as i64) as i64) { 2 } else if __sw == ((9 as i64) as i64) { 2 } else if __sw == ((10 as i64) as i64) { 2 } else if __sw == ((11 as i64) as i64) { 2 } else { 1 };
    }
    4 => {
    return 0;
    __pc = 3;
    }
    5 => {
    __pc = if (!(obj != PTR_NULL)) { 4 } else { 3 };
    }
    _ => { break; }
    }
    }
    return 0;
}

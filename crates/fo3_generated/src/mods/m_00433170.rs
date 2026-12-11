pub fn g00433170_fn_0(env: &mut Env, context: u32, unused: u32, item: u32, flag: bool) -> bool {
    let mut __pc: u32 = 7;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return false;
    __pc = 0;
    }
    2 => {
    __pc = 1;
    }
    3 => {
    return true;
    __pc = 2;
    }
    4 => {
    __pc = 1;
    }
    5 => {
    __pc = if flag { 4 } else { 3 };
    }
    6 => {
    let __sw: i64 = ((env.fix::<u8>(item + 38) as i64) as i64);
    __pc = if __sw == ((2 as i64) as i64) { 5 } else if __sw == ((3 as i64) as i64) { 5 } else if __sw == ((4 as i64) as i64) { 5 } else if __sw == ((5 as i64) as i64) { 3 } else if __sw == ((6 as i64) as i64) { 3 } else { 2 };
    }
    7 => {
    __pc = if (item != PTR_NULL) { 6 } else { 1 };
    }
    _ => { break; }
    }
    }
    return false;
}

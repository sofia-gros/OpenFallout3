pub fn g00501350_fn_0(env: &mut Env, reference: u32) -> bool {
    let mut result: bool = false;
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return result;
    __pc = 0;
    }
    2 => {
    __pc = 1;
    }
    3 => {
    let __t1 = true;
    result = __t1;
    __pc = 2;
    }
    4 => {
    let __sw: i64 = (((env.fix::<u8>(env.fix::<u32>(reference + 28) + 4) as u32) as i64) as i64);
    __pc = if __sw == ((13 as i64) as i64) { 3 } else if __sw == ((21 as i64) as i64) { 3 } else if __sw == ((27 as i64) as i64) { 3 } else if __sw == ((28 as i64) as i64) { 3 } else if __sw == ((32 as i64) as i64) { 3 } else if __sw == ((33 as i64) as i64) { 3 } else if __sw == ((37 as i64) as i64) { 3 } else if __sw == ((38 as i64) as i64) { 3 } else if __sw == ((39 as i64) as i64) { 3 } else if __sw == ((44 as i64) as i64) { 3 } else if __sw == ((45 as i64) as i64) { 3 } else { 1 };
    }
    5 => {
    __pc = if ((reference != PTR_NULL) && (env.fix::<u32>(reference + 28) != PTR_NULL)) { 4 } else { 1 };
    }
    6 => {
    result = false;
    __pc = 5;
    }
    _ => { break; }
    }
    }
    return false;
}

pub fn g00469000_fn_0(env: &mut Env, obj: u32) -> bool {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return true;
    __pc = 0;
    }
    2 => {
    return false;
    __pc = 1;
    }
    3 => {
    let __sw: i64 = ((env.fix::<u8>(env.fix::<u32>(obj + 28) + 4) as i64) as i64);
    __pc = if __sw == ((35 as i64) as i64) { 2 } else if __sw == ((42 as i64) as i64) { 2 } else if __sw == ((43 as i64) as i64) { 2 } else if __sw == ((51 as i64) as i64) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return false;
}

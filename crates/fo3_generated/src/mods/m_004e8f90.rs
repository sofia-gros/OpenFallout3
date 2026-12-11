pub fn g004e8f90_m_FUN_004e8f90_0(env: &mut Env, this_: u32, unused: i32) -> bool {
    let mut __pc: u32 = 4;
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
    return true;
    __pc = 1;
    }
    3 => {
    let __sw: i64 = ((env.fix::<u8>(env.fix::<u32>(this_ + 28) + 4) as i64) as i64);
    __pc = if __sw == ((13 as i64) as i64) { 2 } else if __sw == ((21 as i64) as i64) { 2 } else if __sw == ((23 as i64) as i64) { 2 } else if __sw == ((28 as i64) as i64) { 2 } else if __sw == ((30 as i64) as i64) { 2 } else if __sw == ((34 as i64) as i64) { 2 } else if __sw == ((35 as i64) as i64) { 2 } else { 1 };
    }
    4 => {
    __pc = if (env.fix::<u32>(this_ + 28) != PTR_NULL) { 3 } else { 1 };
    }
    _ => { break; }
    }
    }
    return false;
}

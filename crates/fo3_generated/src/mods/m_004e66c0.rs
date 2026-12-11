pub fn g004e66c0_m_FUN_004e66c0_0(env: &mut Env, this_: u32) -> u32 {
    let mut result: u32 = 0;
    let mut form: u32 = 0;
    let mut type_: u32 = 0;
    let mut __pc: u32 = 10;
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
    let __t1 = ((form + 100) as u32);
    result = __t1;
    __pc = 2;
    }
    4 => {
    __pc = 1;
    }
    5 => {
    let __t2 = ((form + 48) as u32);
    result = __t2;
    __pc = 4;
    }
    6 => {
    let __sw: i64 = ((type_ as i64) as i64);
    __pc = if __sw == ((27 as i64) as i64) { 5 } else if __sw == ((42 as i64) as i64) { 3 } else if __sw == ((43 as i64) as i64) { 3 } else { 1 };
    }
    7 => {
    type_ = (env.fix::<u8>(form + 4) as u32);
    __pc = 6;
    }
    8 => {
    __pc = if (form != PTR_NULL) { 7 } else { 1 };
    }
    9 => {
    form = env.fix::<u32>(this_ + 28);
    __pc = 8;
    }
    10 => {
    result = (0 as u32);
    __pc = 9;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}

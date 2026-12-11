pub fn g008da580_m_GetBase_2(env: &mut Env, this_: u32) -> u32 {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (0 as u32);
    __pc = 0;
    }
    2 => {
    return (this_ + 16);
    __pc = 1;
    }
    3 => {
    __pc = if (this_ != PTR_NULL) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}

pub fn g008da580_m_GetSub_1(env: &mut Env, this_: u32) -> u32 {
    let mut base: u32 = 0;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (0 as u32);
    __pc = 0;
    }
    2 => {
    return (if ((env.fix::<u8>(base + 24) as i32) == (1 as i32)) { (env.ptr_add((base as u32), (env.fix::<i8>(base + 16) as i64)) as u32) } else { (0 as u32) });
    __pc = 1;
    }
    3 => {
    base = g008da580_m_GetBase_2(env, env.fix::<u32>(this_ + 8));
    __pc = 2;
    }
    4 => {
    __pc = if (this_ != PTR_NULL) { 3 } else { 1 };
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}

pub fn g008da580_m_FUN_008da580_0(env: &mut Env, this_: u32) -> bool {
    let mut result: bool = false;
    let mut sub: u32 = 0;
    let mut kind: i32 = 0;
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
    let __t1 = (((kind as i32) == (6 as i32)) || ((kind as i32) == (7 as i32)));
    result = __t1;
    __pc = 1;
    }
    3 => {
    kind = (env.fix::<u8>(sub + 216) as i32);
    __pc = 2;
    }
    4 => {
    __pc = if (sub != PTR_NULL) { 3 } else { 1 };
    }
    5 => {
    sub = (if (env.fix::<u32>(this_ + 16) != PTR_NULL) { g008da580_m_GetSub_1(env, env.fix::<u32>(this_ + 16)) } else { (0 as u32) });
    __pc = 4;
    }
    6 => {
    result = true;
    __pc = 5;
    }
    _ => { break; }
    }
    }
    return false;
}

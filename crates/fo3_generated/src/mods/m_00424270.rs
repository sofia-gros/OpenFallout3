pub fn g00424270_m_GetMember_1(env: &mut Env, this_: u32) -> u32 {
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
    return (env.fix::<u32>(this_ + 8) + 16);
    __pc = 1;
    }
    3 => {
    __pc = if ((this_ != PTR_NULL) && (env.fix::<u32>(this_ + 8) != PTR_NULL)) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}

pub fn g00424270_m_FUN_00424270_0(env: &mut Env, this_: u32, output: u32) -> u32 {
    let mut value: i32 = 0;
    let mut member: u32 = 0;
    let mut __pc: u32 = 7;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return output;
    __pc = 0;
    }
    2 => {
    let __t1 = value;
    env.set_fix::<i32>(output, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = env.fix::<i32>(member + 28);
    value = __t2;
    __pc = 2;
    }
    4 => {
    let __t3 = 0;
    value = __t3;
    __pc = 2;
    }
    5 => {
    __pc = if (member != PTR_NULL) { 3 } else { 4 };
    }
    6 => {
    member = g00424270_m_GetMember_1(env, this_);
    __pc = 5;
    }
    7 => {
    __pc = 6;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}

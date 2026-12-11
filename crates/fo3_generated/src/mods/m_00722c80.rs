pub fn g00722c80_m_FUN_00722c80_0(env: &mut Env, this_: u32, key: u32) -> u32 {
    let mut result: u32 = 0;
    let mut n: u32 = 0;
    let mut it: u32 = 0;
    let mut __pc: u32 = 9;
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
    let __t2 = env.fix::<u32>(n + 4);
    n = __t2;
    __pc = 3;
    }
    3 => {
    __pc = if ((n != PTR_NULL) && (!(result != PTR_NULL))) { 6 } else { 1 };
    }
    4 => {
    let __t1 = it;
    result = __t1;
    __pc = 2;
    }
    5 => {
    __pc = if ((it != PTR_NULL) && (env.fix::<u32>(it + 4) == key)) { 4 } else { 2 };
    }
    6 => {
    it = env.fix::<u32>(n + 0);
    __pc = 5;
    }
    7 => {
    n = (this_ + 232);
    __pc = 3;
    }
    8 => {
    __pc = if ((key != PTR_NULL) && (env.fix::<u32>((this_ + 232) + 0) != PTR_NULL)) { 7 } else { 1 };
    }
    9 => {
    result = (0 as u32);
    __pc = 8;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}

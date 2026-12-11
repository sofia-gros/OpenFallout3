pub fn g0078d110_m_FUN_0078d110_0(env: &mut Env, this_: u32, which: u32, key: u32) -> u32 {
    let mut item: u32 = 0;
    let mut result: u32 = 0;
    let mut entry: u32 = 0;
    let mut __pc: u32 = 12;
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
    return result;
    __pc = 1;
    }
    3 => {
    __pc = 4;
    }
    4 => {
    __pc = if (((item != PTR_NULL) && (env.fix::<u32>(item + 4) != PTR_NULL)) && (!(result != PTR_NULL))) { 8 } else { 2 };
    }
    5 => {
    let __t1 = entry;
    result = __t1;
    __pc = 3;
    }
    6 => {
    __pc = if ((env.fix::<u32>(entry + 40) as u32) == (key as u32)) { 5 } else { 3 };
    }
    7 => {
    let __t2 = env.fix::<u32>(item + 4);
    item = __t2;
    __pc = 6;
    }
    8 => {
    entry = (env.fix::<u32>(item + 4) as u32);
    __pc = 7;
    }
    9 => {
    let __t3 = env.fix::<u32>((this_ + 68) + ((which as u32) * 4));
    item = __t3;
    let __t4 = (0 as u32);
    result = __t4;
    let _ = __t4;
    __pc = 4;
    }
    10 => {
    __pc = if ((which as u32) <= (5 as u32)) { 9 } else { 1 };
    }
    11 => {
    __pc = 10;
    }
    12 => {
    __pc = 11;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}

pub fn g0057b490_m_FUN_0057b490_0(env: &mut Env, this_: u32, first: i32, second: i32) -> bool {
    let mut link: u32 = 0;
    let mut item: u32 = 0;
    let mut __pc: u32 = 9;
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
    let __t1 = env.fix::<u32>(link + 4);
    link = __t1;
    __pc = 3;
    }
    3 => {
    __pc = if (link != PTR_NULL) { 8 } else { 1 };
    }
    4 => {
    return true;
    __pc = 2;
    }
    5 => {
    __pc = if (((env.fix::<i32>(item + 20) as i32) == (first as i32)) && ((env.fix::<i32>(item + 12) as i32) == (second as i32))) { 4 } else { 2 };
    }
    6 => {
    return false;
    __pc = 5;
    }
    7 => {
    __pc = if (!(item != PTR_NULL)) { 6 } else { 5 };
    }
    8 => {
    item = env.fix::<u32>(link + 0);
    __pc = 7;
    }
    9 => {
    link = env.fix::<u32>(this_ + 252);
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return false;
}

pub fn g0043c590_m_FUN_0043c590_0(env: &mut Env, this_: u32, entry: u32) -> () {
    let mut index: u32 = 0;
    let mut slot: u32 = 0;
    let mut old: u32 = 0;
    let mut __pc: u32 = 10;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    env.set_fix::<u16>(this_ + 386, ((env.fix::<u16>(this_ + 386)) - 1));
    __pc = 0;
    }
    2 => {
    __pc = if ((index as u32) == ((((env.fix::<u16>(this_ + 386) as i32) - (1 as i32)) as u16) as u32)) { 1 } else { 0 };
    }
    3 => {
    env.set_fix::<u16>(this_ + 388, ((env.fix::<u16>(this_ + 388)) - 1));
    __pc = 2;
    }
    4 => {
    __pc = if (old != PTR_NULL) { 3 } else { 2 };
    }
    5 => {
    let __t1 = (0 as u32);
    env.set_fix::<u32>(slot, __t1);
    __pc = 4;
    }
    6 => {
    old = env.fix::<u32>(slot);
    __pc = 5;
    }
    7 => {
    slot = (env.fix::<u32>(this_ + 380) + ((index as u32) * 4));
    __pc = 6;
    }
    8 => {
    __pc = if ((index as u32) < (env.fix::<u16>(this_ + 386) as u32)) { 7 } else { 0 };
    }
    9 => {
    index = env.fix::<u32>(entry + 80);
    __pc = 8;
    }
    10 => {
    __pc = if (entry != PTR_NULL) { 9 } else { 0 };
    }
    _ => { break; }
    }
    }
}

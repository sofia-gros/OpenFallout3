pub fn g00755300_m_FUN_00755300_0(env: &mut Env, this_: u32, w: bool, b: bool, l: bool) -> () {
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = ((env.fix::<bool>(this_ + 383) as bool) | (l as bool));
    env.set_fix::<bool>(this_ + 383, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = ((env.fix::<bool>(this_ + 382) as bool) | (w as bool));
    env.set_fix::<bool>(this_ + 382, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = ((env.fix::<bool>(this_ + 381) as bool) | (b as bool));
    env.set_fix::<bool>(this_ + 381, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = true;
    env.set_fix::<bool>(this_ + 380, __t4);
    __pc = 3;
    }
    _ => { break; }
    }
    }
}

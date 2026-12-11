pub fn g00ab6f00_m_FUN_00ab6f00_0(env: &mut Env, this_: u32) -> () {
    let mut n: u32 = 0;
    let mut i: u32 = 0;
    let mut child: u32 = 0;
    let mut __pc: u32 = 7;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    i = ((i) + 1);
    __pc = 2;
    }
    2 => {
    __pc = if ((i as u32) < (n as u32)) { 5 } else { 0 };
    }
    3 => {
    let __t1 = (1 as u8);
    env.set_fix::<u8>(child + 216, __t1);
    __pc = 1;
    }
    4 => {
    __pc = if (child != PTR_NULL) { 3 } else { 1 };
    }
    5 => {
    child = env.fix::<u32>(env.fix::<u32>(this_ + 208) + ((i as u32) * 4));
    __pc = 4;
    }
    6 => {
    i = (0 as u32);
    __pc = 2;
    }
    7 => {
    n = (env.fix::<u16>(this_ + 214) as u32);
    __pc = 6;
    }
    _ => { break; }
    }
    }
}

pub fn g00a473d0_m_SetString_0(env: &mut Env, this_: u32, apString: u32) -> () {
    let mut len: u32 = 0;
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    let __t1 = (env.alloc(((len as u32) + (1 as u32)) as usize) as u32);
    env.set_fix::<u32>((this_ + 8) + 0, __t1);
    __pc = 1;
    }
    3 => {
    len = (env.fix_strlen(apString) as u32);
    __pc = 2;
    }
    4 => {
    __pc = if (apString != PTR_NULL) { 3 } else { 0 };
    }
    5 => {
    let __t2 = (0 as u32);
    env.set_fix::<u32>((this_ + 8) + 0, __t2);
    __pc = 4;
    }
    6 => {
    __pc = 5;
    }
    _ => { break; }
    }
    }
}

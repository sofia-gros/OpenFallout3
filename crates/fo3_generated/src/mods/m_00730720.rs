pub fn g00730720_m_FUN_00730720_0(env: &mut Env, this_: u32, value: i32) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (0 as u32);
    env.set_fix::<u32>(this_ + 676, __t1);
    __pc = 0;
    }
    2 => {
    __pc = if ((env.fix::<u32>(this_ + 676) as u32) == (value as u32)) { 1 } else { 0 };
    }
    _ => { break; }
    }
    }
}

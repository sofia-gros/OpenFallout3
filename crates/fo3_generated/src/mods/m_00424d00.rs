pub fn g00424d00_m_FUN_00424d00_0(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    let __t1 = (env.obj_base(2, 1) as u32);
    env.set_fix::<u32>(this_ + 0, __t1);
    __pc = 1;
    }
    _ => { break; }
    }
    }
}

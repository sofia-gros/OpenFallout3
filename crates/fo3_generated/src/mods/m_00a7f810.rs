pub fn g00a7f810_m_FUN_00a7f810_0(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (this_ as i32);
    env.set_g::<i32>(6, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (env.obj_base(5, 4) as i32);
    env.set_fix::<i32>(this_ + 0, __t2);
    __pc = 1;
    }
    _ => { break; }
    }
    }
}

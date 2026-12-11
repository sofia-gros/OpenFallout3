pub fn g00c4f270_m_FUN_00c4f270_0(env: &mut Env, this_: u32, aeType: i32) -> () {
    let mut saved: i32 = 0;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = aeType;
    env.set_fix::<i32>(this_ + 144, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = ((env.fix::<i32>(this_ + 188) as i32) + (1 as i32));
    env.set_fix::<i32>(this_ + 188, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = saved;
    env.set_fix::<i32>(((env.ptr_add((this_ as u32), (148 as i64)) as u32) + ((env.fix::<i32>(this_ + 188) as u32) * 4)), __t3);
    __pc = 2;
    }
    4 => {
    saved = env.fix::<i32>(this_ + 144);
    __pc = 3;
    }
    _ => { break; }
    }
    }
}

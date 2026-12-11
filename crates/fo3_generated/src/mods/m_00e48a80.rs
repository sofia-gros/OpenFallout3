pub fn g00e48a80_m_InitGroupFilterPointers_0(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = env.obj_base(0, 4);
    env.set_fix::<u32>(this_ + 0, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = env.obj_base(1, 4);
    env.set_fix::<u32>(this_ + 8, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = env.obj_base(3, 4);
    env.set_fix::<u32>(this_ + 12, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = env.obj_base(4, 4);
    env.set_fix::<u32>(this_ + 16, __t4);
    __pc = 3;
    }
    5 => {
    let __t5 = env.obj_base(2, 4);
    env.set_fix::<u32>(this_ + 20, __t5);
    __pc = 4;
    }
    _ => { break; }
    }
    }
}

pub fn g00e3c240_m_FUN_00e3c240_0(env: &mut Env, this_: u32, aiIndex: i32, auValue: u16) -> () {
    let mut p: u32 = 0;
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = auValue;
    env.set_fix::<u16>((env.ptr_add(env.ptr_add(p, (((((aiIndex as i32) * (4 as i32)) as i64)) * 4)), (((3 as i64)) * 4)) as u32), __t1);
    __pc = 0;
    }
    2 => {
    p = env.fix::<u32>((env.ptr_add((this_ as u32), (36 as i64)) as u32));
    __pc = 1;
    }
    _ => { break; }
    }
    }
}

pub fn g00603800_m_FUN_00603800_0(env: &mut Env, this_: u32) -> () {
    let mut p: u32 = 0;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = p;
    env.set_fix::<u32>((env.ptr_add((this_ as u32), (4 as i64)) as u32), __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = p;
    env.set_fix::<u32>((env.ptr_add((this_ as u32), (44 as i64)) as u32), __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = (14690016 as u32);
    env.set_fix::<u32>((this_ as u32), __t3);
    __pc = 2;
    }
    4 => {
    p = (14437824 as u32);
    __pc = 3;
    }
    _ => { break; }
    }
    }
}

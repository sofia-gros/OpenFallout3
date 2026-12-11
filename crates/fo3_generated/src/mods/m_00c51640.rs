pub fn g00c51640_m_FUN_00c51640_0(env: &mut Env, this_: u32) -> u32 {
    let mut q: u32 = 0;
    let mut __pc: u32 = 9;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (this_ as u32);
    __pc = 0;
    }
    2 => {
    let __t1 = (env.obj_base(30, 4) as u32);
    env.set_fix::<u32>(this_ + 0, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = 0;
    env.set_fix::<i32>(q, __t2);
    __pc = 2;
    }
    4 => {
    q = (env.ptr_add((this_ as u32), (16 as i64)) as u32);
    __pc = 3;
    }
    5 => {
    let __t3 = (1 as u8);
    env.set_fix::<u8>((env.ptr_add((this_ as u32), (12 as i64)) as u32), __t3);
    __pc = 4;
    }
    6 => {
    let __t4 = 0;
    env.set_fix::<i32>((env.ptr_add((this_ as u32), (8 as i64)) as u32), __t4);
    __pc = 5;
    }
    7 => {
    let __t5 = env.lit_str(&[64, 121, 108]);
    env.set_fix::<u32>(this_ + 0, __t5);
    __pc = 6;
    }
    8 => {
    let __t6 = (0 as u8);
    env.set_fix::<u8>((env.ptr_add((this_ as u32), (4 as i64)) as u32), __t6);
    __pc = 7;
    }
    9 => {
    let __t7 = (env.obj_base(29, 4) as u32);
    env.set_fix::<u32>(this_ + 0, __t7);
    __pc = 8;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}

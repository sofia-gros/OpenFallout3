pub fn g00ddfb80_fn_0(env: &mut Env, self_: u32, arg1: i32, src: u32) -> u32 {
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return self_;
    __pc = 0;
    }
    2 => {
    let __t1 = (0 as u32);
    env.set_fix::<u32>((env.ptr_add((self_ as u32), (16 as i64)) as u32), __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = env.fix::<u32>((env.ptr_add((src as u32), (4 as i64)) as u32));
    env.set_fix::<u32>((env.ptr_add((self_ as u32), (12 as i64)) as u32), __t2);
    __pc = 2;
    }
    4 => {
    let __t3 = env.fix::<u32>((env.ptr_add((src as u32), (0 as i64)) as u32));
    env.set_fix::<u32>((env.ptr_add((self_ as u32), (8 as i64)) as u32), __t3);
    __pc = 3;
    }
    5 => {
    let __t4 = (env.obj_base(11, 4) as u32);
    env.set_fix::<u32>(self_ + 0, __t4);
    __pc = 4;
    }
    6 => {
    let __t5 = (1 as u16);
    env.set_fix::<u16>((env.ptr_add((self_ as u32), (6 as i64)) as u32), __t5);
    __pc = 5;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}

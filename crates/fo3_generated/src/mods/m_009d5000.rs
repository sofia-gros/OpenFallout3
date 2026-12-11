pub fn g009d5000_fn_0(env: &mut Env, o: u32) -> () {
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (env.obj_base(13, 0) as u32);
    env.set_fix::<u32>(o + 0, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = 14;
    env.set_fix::<i32>(o + 12, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = (1 as u16);
    env.set_fix::<u16>(o + 6, __t3);
    __pc = 2;
    }
    4 => {
    __pc = if (o != PTR_NULL) { 3 } else { 0 };
    }
    _ => { break; }
    }
    }
}

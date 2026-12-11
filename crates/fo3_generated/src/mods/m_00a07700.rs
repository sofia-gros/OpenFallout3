pub fn g00a07700_fn_0(env: &mut Env, p: u32) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (env.obj_base(21, 1) as u32);
    env.set_fix::<u32>(p, __t1);
    __pc = 0;
    }
    2 => {
    __pc = if (p != PTR_NULL) { 1 } else { 0 };
    }
    _ => { break; }
    }
    }
}

pub fn g00dfde30_fn_0(env: &mut Env, apObject: u32) -> () {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = env.obj_base(5, 4);
    env.set_fix::<u32>(((apObject as u32) as u32), __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (1 as u16);
    env.set_fix::<u16>((env.ptr_add((apObject as u32), (6 as i64)) as u32), __t2);
    __pc = 1;
    }
    3 => {
    __pc = if (apObject != PTR_NULL) { 2 } else { 0 };
    }
    _ => { break; }
    }
    }
}

pub fn g005f24b0_fn_0(env: &mut Env, mut apFirst: u32, mut aiCount: u32) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = if ((aiCount as u32) > (0 as u32)) { 4 } else { 0 };
    }
    2 => {
    aiCount = ((aiCount) - 1);
    __pc = 1;
    }
    3 => {
    let __t1 = (env.ptr_add((apFirst as u32), (84 as i64)) as u32);
    apFirst = __t1;
    __pc = 2;
    }
    4 => {
    let __t2 = (env.obj_base(1, 4) as u32);
    env.set_fix::<u32>((apFirst as u32), __t2);
    __pc = 3;
    }
    _ => { break; }
    }
    }
}

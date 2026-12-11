pub fn g009dabd0_fn_0(env: &mut Env, pThis: u32, iUnused: i32, pResult: u32) -> () {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = 12;
    env.set_fix::<i32>(pResult + 20, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (env.ptr_add((pThis as u32), (12 as i64)) as u32);
    env.set_fix::<u32>(pResult + 16, __t2);
    __pc = 1;
    }
    3 => {
    __pc = 2;
    }
    _ => { break; }
    }
    }
}

pub fn g009dabd0_vdisp_1(env: &mut Env, obj: u32, a0: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}

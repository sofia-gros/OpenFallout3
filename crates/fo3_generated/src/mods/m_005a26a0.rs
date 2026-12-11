pub fn g005a26a0_fn_0(env: &mut Env) -> () {
    let mut v0: u32 = 0;
    let mut __pc: u32 = 7;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (0 as u8);
    env.set_g::<u8>(29, __t1);
    __pc = 0;
    }
    2 => {
    __pc = if (((v0 as i32) as i32) < ((env.obj_base(28, 4) as i32) as i32)) { 6 } else { 1 };
    }
    3 => {
    v0 = env.ptr_add(v0, 4);
    __pc = 2;
    }
    4 => {
    let __t2 = (0 as u32);
    env.set_fix::<u32>(v0, __t2);
    __pc = 3;
    }
    5 => {
    __pc = 4;
    }
    6 => {
    __pc = if (env.fix::<u32>(v0) != 0) { 5 } else { 3 };
    }
    7 => {
    v0 = env.obj_base(27, 548);
    __pc = 6;
    }
    _ => { break; }
    }
    }
}

pub fn g005a26a0_vdisp_1(env: &mut Env, obj: u32, a0: i32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}

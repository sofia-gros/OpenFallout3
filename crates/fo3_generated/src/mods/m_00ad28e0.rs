pub fn g00ad28e0_fn_0(env: &mut Env, apDummy: u32) -> () {
    let mut r: u32 = 0;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = ((env.fix::<u32>((env.ptr_add(r, (48 as i64)) as u32)) as u32) | (131072 as u32));
    env.set_fix::<u32>((env.ptr_add(r, (48 as i64)) as u32), __t1);
    __pc = 0;
    }
    2 => {
    __pc = if (r != PTR_NULL) { 1 } else { 0 };
    }
    3 => {
    r = g00ad28e0_vdisp_1(env, apDummy);
    __pc = 2;
    }
    4 => {
    __pc = if (apDummy != PTR_NULL) { 3 } else { 0 };
    }
    _ => { break; }
    }
    }
}

pub fn g00ad28e0_vdisp_1(env: &mut Env, obj: u32) -> u32 {
    let __v = env.fix::<u32>(obj);

    PTR_NULL
}

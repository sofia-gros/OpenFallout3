pub fn g00724e50_fn_0(env: &mut Env, actor: u32) -> () {
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    __pc = if (env.fix::<u8>(actor + 180) != 0) { 1 } else { 0 };
    }
    3 => {
    __pc = 0;
    }
    4 => {
    __pc = if (env.fix::<u8>(actor + 121) != 0) { 3 } else { 0 };
    }
    5 => {
    __pc = if g00724e50_vdisp_2(env, actor) { 2 } else { 4 };
    }
    6 => {
    __pc = if (actor != PTR_NULL) { 5 } else { 0 };
    }
    _ => { break; }
    }
    }
}

pub fn g00724e50_vdisp_1(env: &mut Env, obj: u32, a0: f32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}

pub fn g00724e50_vdisp_2(env: &mut Env, obj: u32) -> bool {
    let __v = env.fix::<u32>(obj);

    false
}

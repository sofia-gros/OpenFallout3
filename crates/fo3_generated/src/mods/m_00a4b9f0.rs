pub fn g00a4b9f0_m_FUN_00a4b9f0_0(env: &mut Env, this_: u32, afValue1: f32, afValue2: f32) -> () {
    let mut ui: u32 = 0;
    let mut p: u32 = 0;
    let mut __pc: u32 = 7;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = ui;
    ui = ((__t1) + 1);
    __pc = 2;
    }
    2 => {
    __pc = if ((ui as u32) < (3 as u32)) { 5 } else { 0 };
    }
    3 => {
    __pc = 1;
    }
    4 => {
    __pc = if (p != PTR_NULL) { 3 } else { 1 };
    }
    5 => {
    p = env.fix::<u32>((env.ptr_add((this_ as u32), (56 as i64)) as u32) + ((ui as u32) * 4));
    __pc = 4;
    }
    6 => {
    let __t2 = (0 as u32);
    ui = __t2;
    __pc = 2;
    }
    7 => {
    __pc = 6;
    }
    _ => { break; }
    }
    }
}

pub fn g00a4b9f0_vdisp_1(env: &mut Env, obj: u32, a0: f32, a1: f32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}

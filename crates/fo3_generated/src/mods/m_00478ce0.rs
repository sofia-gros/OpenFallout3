pub fn g00478ce0_fn_0(env: &mut Env, object: u32, value: f32) -> () {
    let mut node: u32 = 0;
    let mut index: u32 = 0;
    let mut child: u32 = 0;
    let mut current: u32 = 0;
    let mut __pc: u32 = 17;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    index = ((index) + 1);
    __pc = 2;
    }
    2 => {
    __pc = if ((index as u32) < (env.fix::<u16>(object + 166) as u32)) { 10 } else { 0 };
    }
    3 => {
    __pc = if (current != 0) { 7 } else { 1 };
    }
    4 => {
    let __t1 = env.fix::<u32>(current + 4);
    current = __t1;
    __pc = 3;
    }
    5 => {
    __pc = 1;
    }
    6 => {
    __pc = 5;
    }
    7 => {
    __pc = if (current == env.obj_base(85, 8)) { 6 } else { 4 };
    }
    8 => {
    current = g00478ce0_vdisp_1(env, child);
    __pc = 3;
    }
    9 => {
    __pc = if (child != 0) { 8 } else { 1 };
    }
    10 => {
    child = env.fix::<u32>(env.fix::<u32>(object + 160) + ((index as u32) * 4));
    __pc = 9;
    }
    11 => {
    index = (0 as u32);
    __pc = 2;
    }
    12 => {
    __pc = if (node != 0) { 14 } else { 11 };
    }
    13 => {
    let __t2 = env.fix::<u32>(node + 48);
    node = __t2;
    __pc = 12;
    }
    14 => {
    let __t3 = value;
    env.set_fix::<f32>(node + 16, __t3);
    __pc = 13;
    }
    15 => {
    node = env.fix::<u32>(object + 12);
    __pc = 12;
    }
    16 => {
    return;
    __pc = 15;
    }
    17 => {
    __pc = if (object == 0) { 16 } else { 15 };
    }
    _ => { break; }
    }
    }
}

pub fn g00478ce0_vdisp_1(env: &mut Env, obj: u32) -> u32 {
    let __v = env.fix::<u32>(obj);

    PTR_NULL
}

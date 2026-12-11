pub fn g00517070_fn_0(env: &mut Env, p: u32) -> u8 {
    let mut bl: u8 = 0;
    let mut eax: u32 = 0;
    let mut __pc: u32 = 17;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 11;
    }
    2 => {
    __pc = 4;
    }
    3 => {
    return bl;
    __pc = 0;
    }
    4 => {
    __pc = 3;
    }
    5 => {
    __pc = 2;
    }
    6 => {
    __pc = 1;
    }
    7 => {
    __pc = if (eax != PTR_NULL) { 6 } else { 5 };
    }
    8 => {
    let __t1 = env.fix::<u32>(eax + 4);
    eax = __t1;
    __pc = 7;
    }
    9 => {
    __pc = 2;
    }
    10 => {
    let __t2 = (1 as u8);
    bl = __t2;
    __pc = 9;
    }
    11 => {
    __pc = if (env.fix::<u32>(eax + 0) == p) { 10 } else { 8 };
    }
    12 => {
    __pc = 1;
    }
    13 => {
    eax = (env.obj_base(266, 8) as u32);
    __pc = 12;
    }
    14 => {
    __pc = 2;
    }
    15 => {
    __pc = if (!(p != PTR_NULL)) { 14 } else { 13 };
    }
    16 => {
    __pc = 15;
    }
    17 => {
    bl = (0 as u8);
    __pc = 16;
    }
    _ => { break; }
    }
    }
    return 0;
}

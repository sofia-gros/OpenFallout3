pub fn g00e36f60_m_FUN_00e36f60_0(env: &mut Env, this_: u32, dt: f32, f: u32) -> () {
    let mut instanceByte: u32 = 0;
    let mut filteredByte: u32 = 0;
    let mut value: u32 = 0;
    let mut deviceStatus: u32 = 0;
    let mut driverInput: u32 = 0;
    let mut __pc: u32 = 8;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = env.fix::<u8>(filteredByte);
    env.set_fix::<u8>(instanceByte, __t1);
    __pc = 0;
    }
    2 => {
    __pc = 1;
    }
    3 => {
    driverInput = env.fix::<u32>((env.ptr_add((this_ as u32), (32 as i64)) as u32));
    __pc = 2;
    }
    4 => {
    deviceStatus = env.fix::<u32>((env.ptr_add((this_ as u32), (156 as i64)) as u32));
    __pc = 3;
    }
    5 => {
    let __t2 = (value as u8);
    env.set_fix::<u8>(filteredByte, __t2);
    __pc = 4;
    }
    6 => {
    value = (env.fix::<u8>(instanceByte) as u32);
    __pc = 5;
    }
    7 => {
    filteredByte = env.ptr_add((f as u32), (13 as i64));
    __pc = 6;
    }
    8 => {
    instanceByte = env.ptr_add((this_ as u32), (176 as i64));
    __pc = 7;
    }
    _ => { break; }
    }
    }
}

pub fn g00e36f60_vdisp_1(env: &mut Env, obj: u32, a0: f32, a1: u32, a2: u32, a3: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}

pub fn g00cafec0_m_GetTableValue_0(env: &mut Env, this_: u32, param_2: i32, param_3: i32) -> f32 {
    let mut v0_64: i32 = 0;
    let mut v0_10: i32 = 0;
    let mut diff: i32 = 0;
    let mut product: i32 = 0;
    let mut index: i32 = 0;
    let mut pfTable: u32 = 0;
    let mut val: f32 = 0.0;
    let mut __pc: u32 = 8;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (env.x87_add((val as f64), (env.fix::<f32>((this_ as u32) + 104) as f64)) as f32);
    __pc = 0;
    }
    2 => {
    val = env.fix::<f32>(pfTable + ((((2 as i32) + (((index as i32) * (3 as i32)) as i32)) as u32) * 4));
    __pc = 1;
    }
    3 => {
    pfTable = (env.fix::<u32>((this_ as u32) + 96) as u32);
    __pc = 2;
    }
    4 => {
    index = ((product as i32) + (param_2 as i32));
    __pc = 3;
    }
    5 => {
    product = ((diff as i32) * (v0_10 as i32));
    __pc = 4;
    }
    6 => {
    diff = ((v0_64 as i32) - (param_3 as i32));
    __pc = 5;
    }
    7 => {
    v0_10 = env.fix::<i32>((this_ as u32) + 16);
    __pc = 6;
    }
    8 => {
    v0_64 = env.fix::<i32>((this_ as u32) + 100);
    __pc = 7;
    }
    _ => { break; }
    }
    }
    return 0.0;
}

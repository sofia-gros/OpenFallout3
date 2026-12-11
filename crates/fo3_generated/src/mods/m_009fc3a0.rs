pub fn g009fc3a0_fn_0(env: &mut Env, apWriter: u32, cursor: u32, args: u32) -> () {
    let mut record: u32 = 0;
    let mut old: f32 = 0.0;
    let mut high: i32 = 0;
    let mut low: i32 = 0;
    let mut whole: i32 = 0;
    let mut out: u32 = 0;
    let mut value: u32 = 0;
    let mut flag: u8 = 0;
    let mut __pc: u32 = 17;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (env.ptr_add(out, (((1 as i64)) * 16)) as u32);
    env.set_fix::<u32>(cursor, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = flag;
    env.set_fix::<u8>(out + 1, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = (1 as u8);
    env.set_fix::<u8>(out + 0, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = value;
    env.set_fix::<u32>(out + 8, __t4);
    __pc = 3;
    }
    5 => {
    let __t5 = (low as u16);
    env.set_fix::<u16>(out + 4, __t5);
    __pc = 4;
    }
    6 => {
    flag = env.fix::<u8>(args + 4);
    __pc = 5;
    }
    7 => {
    let __t6 = (whole as u32);
    env.set_fix::<u32>(out + 12, __t6);
    __pc = 6;
    }
    8 => {
    value = env.fix::<u32>((args + 0));
    __pc = 7;
    }
    9 => {
    let __t7 = (high as u16);
    env.set_fix::<u16>(out + 6, __t7);
    __pc = 8;
    }
    10 => {
    out = (record as u32);
    __pc = 9;
    }
    11 => {
    let __t8 = old;
    env.set_fix::<f32>(record, __t8);
    __pc = 10;
    }
    12 => {
    whole = env.fix::<i32>(apWriter + 72);
    __pc = 11;
    }
    13 => {
    low = env.fix::<i32>(apWriter + 80);
    __pc = 12;
    }
    14 => {
    let __t9 = (((old as f64) + (env.g::<f64>(11) as f64)) as f32);
    old = __t9;
    __pc = 13;
    }
    15 => {
    high = env.fix::<i32>(apWriter + 84);
    __pc = 14;
    }
    16 => {
    old = env.fix::<f32>(record);
    __pc = 15;
    }
    17 => {
    record = env.fix::<u32>(cursor);
    __pc = 16;
    }
    _ => { break; }
    }
    }
}

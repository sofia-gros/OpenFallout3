pub fn g005dcac0_fn_0(env: &mut Env, apVertexA: u32, apVertexB: u32, apVertexC: u32, position: u32, weights: u32) -> bool {
    let mut inverse: f32 = 0.0;
    let mut determinant: f32 = 0.0;
    let mut __pc: u32 = 9;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return true;
    __pc = 0;
    }
    2 => {
    let __t1 = (env.x87_mul(env.x87_sub(env.x87_mul(env.x87_sub((env.fix::<f32>(apVertexA + ((0 as u32) * 4)) as f64), (env.fix::<f32>(position + ((0 as u32) * 4)) as f64)), env.x87_sub((env.fix::<f32>(apVertexB + ((1 as u32) * 4)) as f64), (env.fix::<f32>(position + ((1 as u32) * 4)) as f64))), env.x87_mul(env.x87_sub((env.fix::<f32>(apVertexB + ((0 as u32) * 4)) as f64), (env.fix::<f32>(position + ((0 as u32) * 4)) as f64)), env.x87_sub((env.fix::<f32>(apVertexA + ((1 as u32) * 4)) as f64), (env.fix::<f32>(position + ((1 as u32) * 4)) as f64)))), (inverse as f64)) as f32);
    env.set_fix::<f32>((weights + ((2 as u32) * 4)), __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = (env.x87_mul(env.x87_sub(env.x87_mul(env.x87_sub((env.fix::<f32>(apVertexC + ((0 as u32) * 4)) as f64), (env.fix::<f32>(position + ((0 as u32) * 4)) as f64)), env.x87_sub((env.fix::<f32>(apVertexA + ((1 as u32) * 4)) as f64), (env.fix::<f32>(position + ((1 as u32) * 4)) as f64))), env.x87_mul(env.x87_sub((env.fix::<f32>(apVertexA + ((0 as u32) * 4)) as f64), (env.fix::<f32>(position + ((0 as u32) * 4)) as f64)), env.x87_sub((env.fix::<f32>(apVertexC + ((1 as u32) * 4)) as f64), (env.fix::<f32>(position + ((1 as u32) * 4)) as f64)))), (inverse as f64)) as f32);
    env.set_fix::<f32>((weights + ((1 as u32) * 4)), __t2);
    __pc = 2;
    }
    4 => {
    let __t3 = (env.x87_mul(env.x87_sub(env.x87_mul(env.x87_sub((env.fix::<f32>(apVertexB + ((0 as u32) * 4)) as f64), (env.fix::<f32>(position + ((0 as u32) * 4)) as f64)), env.x87_sub((env.fix::<f32>(apVertexC + ((1 as u32) * 4)) as f64), (env.fix::<f32>(position + ((1 as u32) * 4)) as f64))), env.x87_mul(env.x87_sub((env.fix::<f32>(apVertexC + ((0 as u32) * 4)) as f64), (env.fix::<f32>(position + ((0 as u32) * 4)) as f64)), env.x87_sub((env.fix::<f32>(apVertexB + ((1 as u32) * 4)) as f64), (env.fix::<f32>(position + ((1 as u32) * 4)) as f64)))), (inverse as f64)) as f32);
    env.set_fix::<f32>((weights + ((0 as u32) * 4)), __t3);
    __pc = 3;
    }
    5 => {
    let __t4 = (env.x87_div((1.0f32 as f64), (determinant as f64)) as f32);
    inverse = __t4;
    __pc = 4;
    }
    6 => {
    return false;
    __pc = 5;
    }
    7 => {
    __pc = if ((determinant as f64) == (0.0f64 as f64)) { 6 } else { 5 };
    }
    8 => {
    determinant = (env.x87_sub(env.x87_mul(env.x87_sub((env.fix::<f32>(apVertexB + ((0 as u32) * 4)) as f64), (env.fix::<f32>(apVertexA + ((0 as u32) * 4)) as f64)), env.x87_sub((env.fix::<f32>(apVertexC + ((1 as u32) * 4)) as f64), (env.fix::<f32>(apVertexA + ((1 as u32) * 4)) as f64))), env.x87_mul(env.x87_sub((env.fix::<f32>(apVertexC + ((0 as u32) * 4)) as f64), (env.fix::<f32>(apVertexA + ((0 as u32) * 4)) as f64)), env.x87_sub((env.fix::<f32>(apVertexB + ((1 as u32) * 4)) as f64), (env.fix::<f32>(apVertexA + ((1 as u32) * 4)) as f64)))) as f32);
    __pc = 7;
    }
    9 => {
    __pc = 8;
    }
    _ => { break; }
    }
    }
    return false;
}

use crate::parser::{BinaryOperator, Expr, Statement};
use crate::vm::{ScriptError, ScriptVm};
use fo3_esm::FormId;

#[derive(Default)]
pub struct ExecutionResult {
    pub returned: bool,
    pub activated: bool,
}

impl ExecutionResult {
    pub fn merge(mut self, other: ExecutionResult) -> Self {
        self.returned |= other.returned;
        self.activated |= other.activated;
        self
    }
}

impl ScriptVm {
    pub fn eval_ast_expr(&mut self, expr: &Expr, self_id: Option<FormId>) -> Result<f32, ScriptError> {
        match expr {
            Expr::Number(val) => Ok(*val),
            Expr::String(s) => Ok(s.parse::<f32>().unwrap_or(0.0)),
            Expr::Variable(name) => {
                let v = self.resolve_value(name, self_id);
                Ok(v)
            }
            Expr::FunctionCall {
                subject,
                function,
                args,
            } => {
                // 解決順序 (TEXTPATH-CENSUS-REPORT 参照):
                // パーサは `Quest.Var` 形式のスクリプト変数参照と本物の
                // 関数呼び出しを同じ FunctionCall 形にするため、まず
                // (1) 引数なし + subject ありで、宣言済み変数ストアに
                // 実在する名前なら変数として解決する。次に (2) 関数
                // ディスパッチで評価する。旧実装は (2) を欠き、文字列化
                // して resolve_value に渡していたため、組み込み 4 件
                // (getsecondspassed / getbuttonpressed / getinchargen /
                // getstage 接頭辞) 以外の全関数呼び出しが式位置で無言に
                // 0.0 へ落ちていた (実測: 所持数 100 でも
                // `player.getitemcount 0000000F` が 0.0、条件分岐も不成立)。
                // (3) どちらでもない場合のみ従来の文字列解決へ落とす。
                if args.is_empty() {
                    if let Some(sub) = subject {
                        if let Ok(id) = self.resolve_form_id(sub) {
                            if let Some(v) = self.get_quest_script_variable(id, function) {
                                return Ok(v as f32);
                            }
                            if let Some(v) = self.get_attached_script_variable(id, function) {
                                return Ok(v as f32);
                            }
                        }
                    }
                }
                let subject_id = subject
                    .as_ref()
                    .and_then(|s| self.resolve_form_id(s).ok())
                    .or(self_id);
                match crate::functions::dispatch(
                    &function.to_ascii_lowercase(),
                    args,
                    subject_id,
                    self,
                ) {
                    Ok(Some(v)) => return Ok(v),
                    Ok(None) => {}
                    // 引数形の不一致で全体を止めず、従来解決へ落とす
                    // (旧挙動より悪化させないための保全)。
                    Err(_) => {}
                }
                // 正典テーブルに実在するのにディスパッチ未実装の関数は
                // 無言で 0.0 にせず記録する (execute_statement 側の
                // 記録と同方針)。
                let lower_fn = function.to_ascii_lowercase();
                if crate::scda_table::FUNCTION_TABLE
                    .iter()
                    .any(|f| f.name == lower_fn)
                {
                    self.record_dropped_text_command(&lower_fn);
                }
                let mut cmd = function.clone();
                if let Some(sub) = subject {
                    cmd = format!("{}.{}", sub, function);
                }
                for arg in args {
                    match arg {
                        Expr::Variable(v) => cmd = format!("{} {}", cmd, v),
                        // 文字列リテラルは引用符付きで再構成する
                        // (Statement::Call 側と同じ理由: 字面の保持)。
                        Expr::String(s) => cmd = format!("{} \"{}\"", cmd, s),
                        _ => {
                            let arg_val = self.eval_ast_expr(arg, self_id)?;
                            cmd = format!("{} {}", cmd, arg_val);
                        }
                    }
                }
                Ok(self.resolve_value(&cmd, self_id))
            }
            Expr::BinaryOp { op, left, right } => {
                let l = self.eval_ast_expr(left, self_id)?;
                let r = self.eval_ast_expr(right, self_id)?;
                match op {
                    BinaryOperator::Add => Ok(l + r),
                    BinaryOperator::Sub => Ok(l - r),
                    BinaryOperator::Mul => Ok(l * r),
                    BinaryOperator::Div => {
                        if r == 0.0 {
                            Ok(0.0)
                        } else {
                            Ok(l / r)
                        }
                    }
                    BinaryOperator::Eq => Ok(if (l - r).abs() < 1e-4 { 1.0 } else { 0.0 }),
                    BinaryOperator::Neq => Ok(if (l - r).abs() >= 1e-4 { 1.0 } else { 0.0 }),
                    BinaryOperator::Lt => Ok(if l < r { 1.0 } else { 0.0 }),
                    BinaryOperator::Gt => Ok(if l > r { 1.0 } else { 0.0 }),
                    BinaryOperator::Lte => Ok(if l <= r { 1.0 } else { 0.0 }),
                    BinaryOperator::Gte => Ok(if l >= r { 1.0 } else { 0.0 }),
                    BinaryOperator::And => Ok(if (l != 0.0) && (r != 0.0) { 1.0 } else { 0.0 }),
                    BinaryOperator::Or => Ok(if (l != 0.0) || (r != 0.0) { 1.0 } else { 0.0 }),
                }
            }
        }
    }

    pub fn resolve_variable_name(&self, name: &str, subject: Option<FormId>) -> String {
        let lname = name.to_lowercase();
        if let Some(idx) = lname.find('.') {
            let prefix = &lname[..idx];
            let suffix = &lname[idx + 1..];
            if let Ok(id) = self.resolve_form_id(prefix) {
                if Some(id) == subject {
                    return suffix.to_string();
                }
                return format!("{:08X}.{}", id.0, suffix);
            }
        }
        lname
    }

    pub fn execute_ast_statement(
        &mut self,
        stmt: &Statement,
        self_id: Option<FormId>,
    ) -> Result<ExecutionResult, ScriptError> {
        let mut result = ExecutionResult::default();
        match stmt {
            Statement::Set { target, expr } => {
                let val = self.eval_ast_expr(expr, self_id)?;
                let resolved_target = self.resolve_variable_name(target, self_id);
                self.locals.insert(resolved_target.clone(), val);
                
                // 元のターゲットキーでも登録
                let target_lower = target.to_ascii_lowercase();
                self.locals.insert(target_lower.clone(), val);
                self.globals.insert(target_lower.clone(), val);

                // ドット修飾 (Quest.Var または Ref.Var) の永続化
                if let Some((prefix, sub)) = target_lower.split_once('.') {
                    if let Ok(id) = self.resolve_form_id(prefix) {
                        let hex_key_upper = format!("{:08X}.{}", id.0, sub);
                        let hex_key_lower = format!("{:08x}.{}", id.0, sub);
                        self.locals.insert(hex_key_upper.clone(), val);
                        self.locals.insert(hex_key_lower.clone(), val);
                        self.globals.insert(hex_key_upper, val);
                        self.globals.insert(hex_key_lower, val);
                        if self.quest_manager.quests.contains_key(&id) {
                            // クエストスクリプト変数は SCDA インスタンスへも
                            // 同期する (原典では同一ストア。vm.rs の
                            // set_quest_script_variable 参照)
                            self.set_quest_script_variable(id, sub, val as f64);
                        } else {
                            // オブジェクトスクリプト変数も SCDA インスタンスへ
                            // 同期する (原典では同一ストア。vm.rs の
                            // set_attached_script_variable 参照)。互換ストア
                            // 向けの pending も従来どおり積む。
                            self.set_attached_script_variable(id, sub, val as f64);
                            self.pending_var_updates.push((id, sub.to_string(), val as f64));
                        }
                    }
                } else if let Some(q_id) = self_id {
                    if self.quest_manager.quests.contains_key(&q_id) {
                        self.set_quest_script_variable(q_id, &resolved_target, val as f64);
                    }
                }
            }
            Statement::If {
                condition,
                then_block,
                else_ifs,
                else_block,
            } => {
                let cond_val = self.eval_ast_expr(condition, self_id)?;
                if cond_val != 0.0 {
                    for s in then_block {
                        result = result.merge(self.execute_ast_statement(s, self_id)?);
                        if result.returned {
                            return Ok(result);
                        }
                    }
                    return Ok(result);
                }

                for (ei_cond, ei_block) in else_ifs {
                    let ei_val = self.eval_ast_expr(ei_cond, self_id)?;
                    if ei_val != 0.0 {
                        for s in ei_block {
                            result = result.merge(self.execute_ast_statement(s, self_id)?);
                            if result.returned {
                                return Ok(result);
                            }
                        }
                        return Ok(result);
                    }
                }

                if let Some(eblock) = else_block {
                    for s in eblock {
                        result = result.merge(self.execute_ast_statement(s, self_id)?);
                        if result.returned {
                            return Ok(result);
                        }
                    }
                }
            }
            Statement::Call {
                subject,
                command,
                args,
            } => {
                let lower_cmd = command.to_ascii_lowercase();
                if lower_cmd == "activate" {
                    result.activated = true;
                } else if let Some(_) = crate::functions::dispatch(
                    &lower_cmd,
                    args,
                    subject
                        .as_ref()
                        .map(|s| self.resolve_form_id(s).ok())
                        .flatten()
                        .or(self_id),
                    self,
                )? {
                    // Handled by function dispatcher
                } else {
                    // Fallback to old string execution for unimplemented functions (e.g. some obscure ones)
                    let mut cmd_str = command.clone();
                    if let Some(sub) = subject {
                        cmd_str = format!("{}.{}", sub, command);
                    }
                    for arg in args {
                        if let Expr::Variable(v) = arg {
                            cmd_str = format!("{} {}", cmd_str, v);
                        } else if let Expr::String(s) = arg {
                            // 文字列リテラルは引用符付きで再構成する。
                            // 数値評価すると "1 year later.bik" が 0.0 に化け、
                            // 後段のコマンド解釈が壊れる (実測: CG01 ステージ 5 の
                            // playBink がファイル名 "0" を開こうとした)。
                            // 正典: ScriptFunction テーブル idx 276 playbink の
                            // 第 1 引数は Str であり、SCDA 経路は文字列のまま
                            // 受け取る (scda.rs idx 276)。テキスト経路も同じ
                            // 字面を保たなければならない。
                            cmd_str = format!("{} \"{}\"", cmd_str, s);
                        } else {
                            let arg_val = self.eval_ast_expr(arg, self_id)?;
                            cmd_str = format!("{} {}", cmd_str, arg_val);
                        }
                    }
                    self.execute_statement(&cmd_str, self_id)?;
                }
            }
            Statement::Return => {
                result.returned = true;
            }
            Statement::Activate => {
                result.activated = true;
            }
        }
        Ok(result)
    }
}

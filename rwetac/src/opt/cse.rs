//! Common subexpression elimination (CSE).
//!
//! Uses the results of the available expressions analysis
//! ([`AvailableExpressionsAnalysis`](super::expressions::AvailableExpressionsAnalysis))
//! to replace a computation `x = a op b` with a copy from a temporary when
//! `a op b` is already available, i.e. it was computed on every path to this
//! point and neither `a` nor `b` was assigned since.


use std::collections::{HashMap, HashSet};

use tracing::{debug, instrument};

use crate::opt::cfg::{self, Cfg};
use crate::opt::expressions::{AvailableExpressionsAnalysis, Expression};
use crate::opt::solver::AnalysisResults;
use crate::wtac::wtac_ast::{Instruction, Value, WType};

/// What phase 1 finds: the redundant computations and their expressions.
#[derive(Debug, Default)]
pub struct Redundancies {
    /// Instructions whose expression was already available just before them,
    /// as `(block_id, instr_id)`.
    pub instrs: HashSet<(usize, usize)>,
    /// The expressions that are redundant at least once. Only these get a temp.
    pub expressions: HashSet<Expression>,
}

/// Phase 1: finds every instruction that recomputes an available expression.
///
/// Read-only: nothing in `cfg` is changed. An instruction `x = a op b` is
/// redundant if `a op b` is in its in-fact, the set that holds just before it.
pub fn find_redundancies(
    cfg: &Cfg,
    res: &AnalysisResults<AvailableExpressionsAnalysis>,
) -> Redundancies {
    let mut found = Redundancies::default();

    for (block_id, block) in &cfg.blocks {
        for (instr_id, instr) in &block.lab_instructions {
            // Only Unary/Binary without memory operands are expressions.
            let Some(expression) = Expression::from_instruction(instr) else {
                continue;
            };
            if res.instr_in(*block_id, *instr_id).contains(&expression) {
                debug!("redundant: {instr_id}: {}", instr.to_string().trim());
                found.instrs.insert((*block_id, *instr_id));
                found.expressions.insert(expression);
            }
        }
    }
    found
}

/// Phase 2: gives every redundant expression its own fresh temporary.
///
/// Each temp is also recorded in `cfg.new_locals`, so the optimizer can
/// declare it in the function.
///
/// Names are `tmp.cse.N`. They cannot clash with other variables: the resolver
/// names user variables `name.N` and WTAC generation names its temporaries
/// `tmp.N`, both with only digits after the dot. The counter is the number of
/// locals created so far, so a later round of the fixpoint does not reuse a name.
pub fn assign_temps(cfg: &mut Cfg, expressions: &HashSet<Expression>) -> HashMap<Expression, String> {
    // Sorted so the numbering is the same on every run: a HashSet has no fixed
    // order, and the before/after comparison should not change between runs.
    let mut sorted: Vec<&Expression> = expressions.iter().collect();
    sorted.sort_by_key(|expression| format!("{expression:?}"));

    let mut temps = HashMap::new();
    for expression in sorted {
        let name = format!("tmp.cse.{}", cfg.new_locals.len());
        debug!("{name} holds {expression:?}");
        cfg.new_locals.push((name.clone(), result_type(expression)));
        temps.insert(expression.clone(), name);
    }
    temps
}

/// The type of the value an expression produces, which is the temp's type.
fn result_type(expression: &Expression) -> WType {
    match expression {
        Expression::Unary { t, .. } | Expression::Binary { t, .. } => t.clone(),
    }
}

/// Phase 3: rewrites every computation of an expression that has a temp.
///
/// - A redundant instruction `x = a op b` becomes the copy `x = temp`.
/// - Any other computation of `a op b` becomes `temp = a op b; x = temp`, so
///   the temp holds the value on every path to the redundant ones.
///
/// Instructions whose expression has no temp are left as they are.
pub fn rewrite(cfg: &mut Cfg, redundancies: &Redundancies, temps: &HashMap<Expression, String>) {
    for (block_id, block) in cfg.blocks.iter_mut() {
        let old = std::mem::take(&mut block.lab_instructions);
        let mut new = Vec::with_capacity(old.len());

        for (instr_id, instr) in old {
            let temp = Expression::from_instruction(&instr)
                .and_then(|expression| temps.get(&expression).map(|name| (name, result_type(&expression))));
            let Some((temp, t)) = temp else {
                new.push(instr);
                continue;
            };
            let temp = Value::Var(temp.clone());
            let dst = dst_of(&instr);

            if redundancies.instrs.contains(&(*block_id, instr_id)) {
                debug!("{instr_id}: {} -> {dst} = {temp}", instr.to_string().trim());
                new.push(Instruction::Copy { src: temp, dst, t });
            } else {
                let mut compute = instr;
                set_dst(&mut compute, temp.clone());
                new.push(compute);
                new.push(Instruction::Copy { src: temp, dst, t });
            }
        }

        // The ids must follow the new order, and stay `block_id * 1000 + index`:
        // the dominator analysis reads the block back out of an id.
        debug_assert!(new.len() < 1000, "block {block_id} has more than 1000 instructions");
        block.lab_instructions = new
            .into_iter()
            .enumerate()
            .map(|(index, instr)| (cfg::get_instr_id(*block_id, index), instr))
            .collect();
    }
}

/// The destination of a Unary or Binary instruction.
fn dst_of(instr: &Instruction) -> Value {
    match instr {
        Instruction::Unary { dst, .. } | Instruction::Binary { dst, .. } => dst.clone(),
        _ => unreachable!("only Unary and Binary instructions are expressions"),
    }
}

/// Replaces the destination of a Unary or Binary instruction.
fn set_dst(instr: &mut Instruction, new_dst: Value) {
    match instr {
        Instruction::Unary { dst, .. } | Instruction::Binary { dst, .. } => *dst = new_dst,
        _ => unreachable!("only Unary and Binary instructions are expressions"),
    }
}

/// Common subexpression elimination.
///
/// Returns `true` if any instruction was rewritten, which is exactly when
/// phase 1 found a redundant one.
#[instrument(skip(cfg, res), level = "Debug")]
pub fn cse(cfg: &mut Cfg, res: &AnalysisResults<AvailableExpressionsAnalysis>) -> bool {
    let redundancies = find_redundancies(cfg, res);
    debug!(
        "{} redundant instructions, {} distinct expressions",
        redundancies.instrs.len(),
        redundancies.expressions.len()
    );
    if redundancies.instrs.is_empty() {
        return false;
    }
    let temps = assign_temps(cfg, &redundancies.expressions);
    rewrite(cfg, &redundancies, &temps);
    true
}

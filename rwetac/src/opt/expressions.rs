//! Available expressions analysis.
//!
//! An expression `s1 op s2` is *available* at a program point if on every path from the
//! entry to that point the expression was evaluated and neither `s1` nor `s2` was
//! assigned afterwards. This is a **forward must** analysis: facts flow from
//! predecessors to successors, and facts are combined with set intersection
//! at join points.
//!
//! Commutative operations are stored with their operands in a fixed order, so
//! `a + b` and `b + a` are the same fact.
//!
//! The analysis results are used by [`cse`](super::cse) to replace a
//! recomputation of an available expression with a copy from a temporary.
use std::collections::{HashMap, HashSet};

use crate::{opt::{cfg::Cfg, liveness, solver::Analysis}, wtac::wtac_ast::Instruction};
use crate::wtac::wtac_ast::{self as W};
use crate::wtac::wtac_ast::UnaryOp;
use crate::wtac::wtac_ast::BinaryOp;
use crate::wtac::wtac_ast::Value;
use crate::wtac::wtac_ast::WType;


/// Expression enum: defines the type expression, fact of the available expression analysis
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Expression{ //mimics wtac_ast.rs Unary and Binary Instructions, removing dst as it is of no use for available expressions analysis, type is however kept as precomputed expression may be cast
    Unary {
        op: UnaryOp,
        src: Value,
        t: WType,
    },
    Binary {
        op: BinaryOp,
        src1: Value,
        src2: Value,
        /// Type of the *destination*, which may differ from the operands
        /// (e.g. a comparison produces an i32 from two i64 operands).
        t: WType,
    },
}

impl Expression {
    fn operands(&self) -> Vec<&Value>{
        match self {
            Expression::Unary { src, .. } => vec![src ],
            Expression::Binary {src1,src2, ..} => vec![src1,src2],
        }
    }
    pub fn from_instruction(instruction: &Instruction) -> Option<Expression>{
        match instruction{
            Instruction::Unary {op, src, t, .. } if !matches!(src, W::Value::Mem{..}) => Some(Expression::Unary {op: op.clone(),src: src.clone(), t: t.clone()}),
            Instruction::Binary {op, src1, src2, t, .. } if !matches!(src1, W::Value::Mem {..}) && !matches!(src2, W::Value::Mem {..}) => {
                // Canonical order for commutative ops, so a+b and b+a are the same fact.
                let (a, b) = if is_commutative(op) && src2 < src1 { (src2, src1) } else { (src1, src2) };
                Some(Expression::Binary { op: op.clone(), src1: a.clone(), src2: b.clone(), t: t.clone() })
            },
            _ => None,
        }
    }
}

fn is_commutative(op: &BinaryOp) -> bool {
    matches!(op, BinaryOp::Add | BinaryOp::Mult | BinaryOp::And | BinaryOp::Or | BinaryOp::Eq | BinaryOp::Neq)
}

/// Forward must analysis: computes which expressions are available at each program point.
///
/// It holds the names of the globals, because a call may write any of them.
#[derive(Debug, Clone)]
pub struct AvailableExpressionsAnalysis {
    globals : HashSet<String>,
}

impl AvailableExpressionsAnalysis {
    /// Takes the globals from `cfg`.
    pub fn new(cfg : &Cfg) -> Self {
        AvailableExpressionsAnalysis { globals: cfg.globals.keys().cloned().collect() }
    }

}

impl Analysis for AvailableExpressionsAnalysis {
    /// Set of available expressions `Expression`
    type Fact = HashSet<Expression>;

    /// Intersection of all predecessor out-facts (must analysis).
    fn combine(&self, facts: &[&Self::Fact]) -> Self::Fact {
        let mut all_set = HashSet::new();

        // Start with the union of all facts, then keep only the expressions that
        // are in every fact.
        for fact in facts {
            all_set.extend(fact.iter().cloned());
        }
        for fact in facts {
            all_set.retain(|x| fact.contains(x));
        }
        all_set
    }

    /// `OUT = (IN - kill) ∪ gen`
    ///
    /// Kills every expression that mentions the defined variable, and at a call every
    /// expression that mentions a global. Then adds the Expression `s1 op s2` itself.
    fn flow(&self, out_fact: &Self::Fact, lab_instr: (usize, &W::Instruction)) -> Self::Fact {
        let mut out_fact = out_fact.clone();

        // KILLS at a call: the callee may write any global, so an expression y op g
        // with a global g may no longer hold afterwards. (same for unary)
        if let Instruction::FCall { .. } = lab_instr.1 {
            out_fact.retain(|expression: &Expression| !expression.operands().iter().any(|v| matches!(v, W::Value::Var(name) if self.globals.contains(name))));
        }

        // GEN: an expression. Loads and stores are already handled.
        if let Some(expression) = Expression::from_instruction(lab_instr.1) {
            out_fact.insert(expression);
        }
        // KILLS: every expression that mentions the defined variable. After GEN so that x = x+1 does not generate x+1 as available expression
        if let Some(def) = liveness::def_of_instr(lab_instr.1) {
            out_fact.retain(|expression: &Expression| !expression.operands().iter().any(|v| matches!(v, W::Value::Var(name) if name == &def)));
        }
        out_fact
    }

    fn direction() -> super::solver::Direction {
        super::solver::Direction::Forwards
    }
    fn describe_fact(&self, fact: &Self::Fact) -> Vec<String> {
        fact.iter()
            .map(|expression: &Expression| match expression {
                Expression::Unary { op, src, t } => {format!("{}{} : {}",op,src,t)}
                Expression::Binary{ op, src1, src2, t } => {format!("{} {} {} : {}", src1, op, src2, t)}
            })
            .collect()
    }
    fn initial_fact(&self) -> Self::Fact {
        HashSet::new()
    }

    /// Seeds the out-fact of every block except the entry with all expressions of
    /// the function, and the entry with the empty set.
    ///
    /// Must analyses start from the top: with the empty set, a loop header
    /// would intersect with the empty out-fact of its back edge and never
    /// keep an expression. The iteration removes the expressions that do not hold.
    fn init_facts(&self, cfg: &Cfg) -> (HashMap<usize, Self::Fact>, HashMap<usize, Self::Fact>) {
        let mut in_facts = HashMap::new();
        let mut out_facts = HashMap::new();

        let all_expressions = all_expressions(cfg);

        // The in-facts are recomputed from the predecessors, except at the entry.
        for block_id in cfg.blocks.keys() {
            in_facts.insert(*block_id, self.initial_fact());
            let out = if *block_id == cfg.get_entry() { HashSet::new() } else { all_expressions.clone() };
            out_facts.insert(*block_id, out);
        }

        (in_facts, out_facts)
    }
}

/// Returns every expression in the function: the
/// start value of the must analysis.
fn all_expressions(cfg : &Cfg) -> HashSet<Expression> {
    let mut all_expressions = HashSet::new();
    for block in cfg.blocks.values() {
        for (_, instr) in &block.lab_instructions {
            if let Some(expression) = Expression::from_instruction(instr)
            {
                all_expressions.insert(expression);
            }
        }
    }
    all_expressions
}
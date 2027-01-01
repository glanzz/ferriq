//! Parser and lowering for OpenQASM 2.0.
//!
//! OpenQASM 2 programs are a flat list of statements where every gate must be
//! defined before it is used, so the program is parsed and lowered to gates in
//! a single pass. Gate definitions are kept as small ASTs and expanded on use.

use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

use ferriq_core::Gate;
use ferriq_gates::standard::*;

use super::lexer::{tokenize, Token, TokenKind};
use super::{
    Measurement, QasmError, Register, MAX_CLBITS, MAX_EXPRESSION_DEPTH, MAX_EXPRESSION_NODES,
    MAX_GATE_EXPANSIONS, MAX_OPERATIONS, MAX_QUBITS,
};

const QELIB1_INC: &str = include_str!("qelib1.inc");

/// Everything the parser produces, before it is turned into a `Circuit`.
pub(crate) struct Lowered {
    pub num_qubits: usize,
    pub num_clbits: usize,
    pub qregs: Vec<Register>,
    pub cregs: Vec<Register>,
    pub ops: Vec<(Arc<dyn Gate>, Vec<usize>)>,
    pub measurements: Vec<Measurement>,
}

/// Parse and lower `source`. With `native` set, standard-library gates that
/// Ferriq implements directly are emitted as that gate; without it every gate
/// is expanded down to `U` and `CX` (used by tests to check the two agree).
pub(crate) fn lower(source: &str, native: bool) -> Result<Lowered, QasmError> {
    let mut state = State {
        defs: HashMap::new(),
        qregs: Vec::new(),
        cregs: Vec::new(),
        num_qubits: 0,
        num_clbits: 0,
        ops: Vec::new(),
        measurements: Vec::new(),
        measured: Vec::new(),
        native,
        qelib1_loaded: false,
        expansions: 0,
    };
    let mut parser = Parser::new(tokenize(source)?, false);
    parser.parse_program(&mut state, true)?;
    Ok(Lowered {
        num_qubits: state.num_qubits,
        num_clbits: state.num_clbits,
        qregs: state.qregs,
        cregs: state.cregs,
        ops: state.ops,
        measurements: state.measurements,
    })
}

// ---------------------------------------------------------------------------
// Expressions
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy)]
enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    Pow,
}

#[derive(Debug, Clone, Copy)]
enum Func {
    Sin,
    Cos,
    Tan,
    Exp,
    Ln,
    Sqrt,
}

impl Func {
    fn from_name(name: &str) -> Option<Self> {
        Some(match name {
            "sin" => Func::Sin,
            "cos" => Func::Cos,
            "tan" => Func::Tan,
            "exp" => Func::Exp,
            "ln" => Func::Ln,
            "sqrt" => Func::Sqrt,
            _ => return None,
        })
    }
}

#[derive(Debug, Clone)]
enum Expr {
    Num(f64),
    /// Index into the enclosing gate definition's parameter list
    Param(usize),
    Neg(Box<Expr>),
    Bin(BinOp, Box<Expr>, Box<Expr>),
    Call(Func, Box<Expr>),
}

impl Expr {
    fn eval(&self, params: &[f64]) -> f64 {
        match self {
            Expr::Num(v) => *v,
            Expr::Param(i) => params[*i],
            Expr::Neg(e) => -e.eval(params),
            Expr::Bin(op, a, b) => {
                let (a, b) = (a.eval(params), b.eval(params));
                match op {
                    BinOp::Add => a + b,
                    BinOp::Sub => a - b,
                    BinOp::Mul => a * b,
                    BinOp::Div => a / b,
                    BinOp::Pow => a.powf(b),
                }
            },
            Expr::Call(f, e) => {
                let x = e.eval(params);
                match f {
                    Func::Sin => x.sin(),
                    Func::Cos => x.cos(),
                    Func::Tan => x.tan(),
                    Func::Exp => x.exp(),
                    Func::Ln => x.ln(),
                    Func::Sqrt => x.sqrt(),
                }
            },
        }
    }
}

// ---------------------------------------------------------------------------
// Gate definitions and program state
// ---------------------------------------------------------------------------

#[derive(Debug)]
struct BodyOp {
    name: String,
    params: Vec<Expr>,
    /// Indices into the definition's qubit-argument list
    args: Vec<usize>,
}

#[derive(Debug)]
struct GateDef {
    num_params: usize,
    num_qubits: usize,
    body: Vec<BodyOp>,
    from_qelib1: bool,
    opaque: bool,
}

struct State {
    defs: HashMap<String, Rc<GateDef>>,
    qregs: Vec<Register>,
    cregs: Vec<Register>,
    num_qubits: usize,
    num_clbits: usize,
    ops: Vec<(Arc<dyn Gate>, Vec<usize>)>,
    measurements: Vec<Measurement>,
    measured: Vec<bool>,
    native: bool,
    qelib1_loaded: bool,
    /// Gate uses expanded so far, bounded by `MAX_GATE_EXPANSIONS`
    expansions: usize,
}

/// A gate argument at the top level: a whole register or one element of it.
#[derive(Debug, Clone)]
enum Operand {
    Register(usize),
    Bit(usize),
}

impl State {
    fn qubit_name(&self, index: usize) -> String {
        bit_name(&self.qregs, index)
    }

    fn signature(&self, name: &str) -> Option<(usize, usize)> {
        match name {
            "U" => Some((3, 1)),
            "CX" => Some((0, 2)),
            _ => self.defs.get(name).map(|d| (d.num_params, d.num_qubits)),
        }
    }

    fn push(
        &mut self,
        gate: Arc<dyn Gate>,
        qubits: Vec<usize>,
        at: &Token,
    ) -> Result<(), QasmError> {
        for &q in &qubits {
            if self.measured[q] {
                return Err(err_at(
                    at,
                    format!(
                        "gate acts on {} after it was measured; mid-circuit measurement is not \
                         supported yet",
                        self.qubit_name(q)
                    ),
                ));
            }
        }
        if self.ops.len() >= MAX_OPERATIONS {
            return Err(err_at(
                at,
                format!("the program expands to more than {MAX_OPERATIONS} gates"),
            ));
        }
        self.ops.push((gate, qubits));
        Ok(())
    }

    /// Emit gate `name` with evaluated `params` on `qubits`, expanding
    /// definitions as needed.
    fn apply(
        &mut self,
        name: &str,
        params: &[f64],
        qubits: &[usize],
        at: &Token,
    ) -> Result<(), QasmError> {
        self.expansions += 1;
        if self.expansions > MAX_GATE_EXPANSIONS {
            return Err(err_at(
                at,
                format!(
                    "the program's gate definitions expand more than {MAX_GATE_EXPANSIONS} times"
                ),
            ));
        }
        match name {
            "U" => {
                return self.push(
                    Arc::new(U3::new(params[0], params[1], params[2])),
                    qubits.to_vec(),
                    at,
                )
            },
            "CX" => return self.push(Arc::new(CNot), qubits.to_vec(), at),
            _ => {},
        }

        let def = match self.defs.get(name) {
            Some(def) => Rc::clone(def),
            None => return Err(err_at(at, format!("unknown gate '{name}'"))),
        };
        if def.opaque {
            return Err(err_at(
                at,
                format!(
                    "gate '{name}' is declared opaque, so Ferriq has no definition to simulate"
                ),
            ));
        }
        if self.native && def.from_qelib1 {
            if let Some(gate) = native_gate(name, params) {
                return self.push(gate, qubits.to_vec(), at);
            }
        }
        for op in &def.body {
            let values: Vec<f64> = op.params.iter().map(|e| e.eval(params)).collect();
            let mapped: Vec<usize> = op.args.iter().map(|&a| qubits[a]).collect();
            self.apply(&op.name, &values, &mapped, at)?;
        }
        Ok(())
    }
}

fn bit_name(regs: &[Register], index: usize) -> String {
    regs.iter()
        .find(|r| index >= r.offset && index < r.offset + r.size)
        .map(|r| format!("{}[{}]", r.name, index - r.offset))
        .unwrap_or_else(|| format!("#{index}"))
}

/// Native Ferriq gate for a qelib1 gate, if one exists.
fn native_gate(name: &str, p: &[f64]) -> Option<Arc<dyn Gate>> {
    Some(match name {
        "u3" | "u" => Arc::new(U3::new(p[0], p[1], p[2])),
        "u2" => Arc::new(U2::new(p[0], p[1])),
        "u1" => Arc::new(U1::new(p[0])),
        "p" => Arc::new(Phase::new(p[0])),
        "cx" => Arc::new(CNot),
        "id" | "u0" => Arc::new(Identity),
        "x" => Arc::new(PauliX),
        "y" => Arc::new(PauliY),
        "z" => Arc::new(PauliZ),
        "h" => Arc::new(Hadamard),
        "s" => Arc::new(SGate),
        "sdg" => Arc::new(SGateDagger),
        "t" => Arc::new(TGate),
        "tdg" => Arc::new(TGateDagger),
        "rx" => Arc::new(RotationX::new(p[0])),
        "ry" => Arc::new(RotationY::new(p[0])),
        "rz" => Arc::new(RotationZ::new(p[0])),
        "sx" => Arc::new(SXGate),
        "sxdg" => Arc::new(SXGateDagger),
        "cz" => Arc::new(CZ),
        "cy" => Arc::new(CY),
        "swap" => Arc::new(Swap),
        "ch" => Arc::new(CH),
        "ccx" => Arc::new(Toffoli),
        "ccz" => Arc::new(CCZ),
        "cswap" => Arc::new(Fredkin),
        "crx" => Arc::new(CRX::new(p[0])),
        "cry" => Arc::new(CRY::new(p[0])),
        "crz" => Arc::new(CRZ::new(p[0])),
        "cu1" | "cp" => Arc::new(CPhase::new(p[0])),
        "rxx" => Arc::new(RXX::new(p[0])),
        "rzz" => Arc::new(RZZ::new(p[0])),
        _ => return None,
    })
}

fn err_at(token: &Token, message: impl Into<String>) -> QasmError {
    QasmError::new(token.line, token.col, message)
}

// ---------------------------------------------------------------------------
// Parser
// ---------------------------------------------------------------------------

struct Parser {
    tokens: Vec<Token>,
    pos: usize,
    in_library: bool,
    /// Current nesting depth inside a parameter expression
    expr_depth: usize,
    /// Operator nodes in the parameter expression being parsed
    expr_nodes: usize,
}

impl Parser {
    fn new(tokens: Vec<Token>, in_library: bool) -> Self {
        Self {
            tokens,
            pos: 0,
            in_library,
            expr_depth: 0,
            expr_nodes: 0,
        }
    }

    fn peek(&self) -> &Token {
        &self.tokens[self.pos]
    }

    fn next(&mut self) -> Token {
        let token = self.tokens[self.pos].clone();
        if !matches!(token.kind, TokenKind::Eof) {
            self.pos += 1;
        }
        token
    }

    fn is_symbol(&self, symbol: &str) -> bool {
        matches!(self.peek().kind, TokenKind::Symbol(s) if s == symbol)
    }

    fn eat_symbol(&mut self, symbol: &str) -> bool {
        if self.is_symbol(symbol) {
            self.pos += 1;
            true
        } else {
            false
        }
    }

    fn expect_symbol(&mut self, symbol: &str) -> Result<Token, QasmError> {
        let token = self.next();
        match token.kind {
            TokenKind::Symbol(s) if s == symbol => Ok(token),
            ref other => {
                Err(err_at(&token, format!("expected '{symbol}', found {}", other.describe())))
            },
        }
    }

    fn expect_ident(&mut self) -> Result<(String, Token), QasmError> {
        let token = self.next();
        match &token.kind {
            TokenKind::Ident(name) => Ok((name.clone(), token.clone())),
            other => Err(err_at(&token, format!("expected a name, found {}", other.describe()))),
        }
    }

    fn expect_integer(&mut self) -> Result<usize, QasmError> {
        let token = self.next();
        match token.kind {
            TokenKind::Number {
                value,
                is_integer: true,
            } => Ok(value as usize),
            ref other => {
                Err(err_at(&token, format!("expected a whole number, found {}", other.describe())))
            },
        }
    }

    fn parse_program(&mut self, state: &mut State, allow_header: bool) -> Result<(), QasmError> {
        if allow_header && matches!(&self.peek().kind, TokenKind::Ident(n) if n == "OPENQASM") {
            let header = self.next();
            let token = self.next();
            match token.kind {
                TokenKind::Number { value, .. } if (2.0..3.0).contains(&value) => {},
                TokenKind::Number { value, .. } => {
                    return Err(err_at(
                        &header,
                        format!("this file is OpenQASM {value}; Ferriq can only import OpenQASM 2"),
                    ))
                },
                ref other => {
                    return Err(err_at(
                        &token,
                        format!("expected a version number, found {}", other.describe()),
                    ))
                },
            }
            self.expect_symbol(";")?;
        }

        loop {
            let token = self.peek().clone();
            let keyword = match &token.kind {
                TokenKind::Eof => return Ok(()),
                TokenKind::Ident(name) => name.clone(),
                other => {
                    return Err(err_at(
                        &token,
                        format!("expected a statement, found {}", other.describe()),
                    ))
                },
            };
            match keyword.as_str() {
                "OPENQASM" => {
                    return Err(err_at(&token, "OPENQASM must be the first statement"));
                },
                "include" => self.parse_include(state)?,
                "qreg" | "creg" => self.parse_register(state)?,
                "gate" => self.parse_gate_definition(state, false)?,
                "opaque" => self.parse_gate_definition(state, true)?,
                "measure" => self.parse_measure(state)?,
                "barrier" => {
                    self.next();
                    // Barriers only constrain optimization; simulation ignores them.
                    self.parse_operand_list(state)?;
                    self.expect_symbol(";")?;
                },
                "reset" => {
                    return Err(err_at(&token, "reset is not supported yet"));
                },
                "if" => {
                    return Err(err_at(
                        &token,
                        "classically controlled operations (if) are not supported yet",
                    ));
                },
                _ => self.parse_gate_application(state)?,
            }
        }
    }

    fn parse_include(&mut self, state: &mut State) -> Result<(), QasmError> {
        self.next();
        let token = self.next();
        let file = match &token.kind {
            TokenKind::Str(s) => s.clone(),
            other => {
                return Err(err_at(
                    &token,
                    format!("expected a file name in quotes, found {}", other.describe()),
                ))
            },
        };
        self.expect_symbol(";")?;
        if file != "qelib1.inc" {
            return Err(err_at(
                &token,
                format!("include \"{file}\" is not supported; only qelib1.inc is built in"),
            ));
        }
        if !state.qelib1_loaded {
            state.qelib1_loaded = true;
            let mut library = Parser::new(tokenize(QELIB1_INC)?, true);
            library.parse_program(state, false)?;
        }
        Ok(())
    }

    fn parse_register(&mut self, state: &mut State) -> Result<(), QasmError> {
        let (kind, kind_token) = self.expect_ident()?;
        let (name, name_token) = self.expect_ident()?;
        self.expect_symbol("[")?;
        let size = self.expect_integer()?;
        self.expect_symbol("]")?;
        self.expect_symbol(";")?;
        if size == 0 {
            return Err(err_at(&kind_token, format!("register '{name}' has size 0")));
        }
        if state
            .qregs
            .iter()
            .chain(&state.cregs)
            .any(|r| r.name == name)
        {
            return Err(err_at(&name_token, format!("register '{name}' is already declared")));
        }
        let (total, limit) = if kind == "qreg" {
            (state.num_qubits, MAX_QUBITS)
        } else {
            (state.num_clbits, MAX_CLBITS)
        };
        if size > limit - total {
            let what = if kind == "qreg" {
                "qubits"
            } else {
                "classical bits"
            };
            return Err(err_at(
                &name_token,
                format!("register '{name}' would take the program past {limit} {what}"),
            ));
        }
        if kind == "qreg" {
            state.qregs.push(Register {
                name,
                size,
                offset: state.num_qubits,
            });
            state.num_qubits += size;
            state.measured.resize(state.num_qubits, false);
        } else {
            state.cregs.push(Register {
                name,
                size,
                offset: state.num_clbits,
            });
            state.num_clbits += size;
        }
        Ok(())
    }

    /// Parse `name[index]` or `name` against the given registers.
    fn parse_operand(
        &mut self,
        regs: &[Register],
        what: &str,
    ) -> Result<(Operand, Token), QasmError> {
        let (name, token) = self.expect_ident()?;
        let reg_index = regs
            .iter()
            .position(|r| r.name == name)
            .ok_or_else(|| err_at(&token, format!("unknown {what} register '{name}'")))?;
        let reg = &regs[reg_index];
        if self.eat_symbol("[") {
            let index_token = self.peek().clone();
            let index = self.expect_integer()?;
            self.expect_symbol("]")?;
            if index >= reg.size {
                return Err(err_at(
                    &index_token,
                    format!(
                        "index {index} is out of range for '{name}', which has size {}",
                        reg.size
                    ),
                ));
            }
            Ok((Operand::Bit(reg.offset + index), token))
        } else {
            Ok((Operand::Register(reg_index), token))
        }
    }

    fn parse_operand_list(&mut self, state: &State) -> Result<Vec<(Operand, Token)>, QasmError> {
        let mut operands = vec![self.parse_operand(&state.qregs, "quantum")?];
        while self.eat_symbol(",") {
            operands.push(self.parse_operand(&state.qregs, "quantum")?);
        }
        Ok(operands)
    }

    fn parse_measure(&mut self, state: &mut State) -> Result<(), QasmError> {
        let keyword = self.next();
        let (qubit, _) = self.parse_operand(&state.qregs, "quantum")?;
        self.expect_symbol("->")?;
        let (clbit, _) = self.parse_operand(&state.cregs, "classical")?;
        self.expect_symbol(";")?;

        let pairs: Vec<(usize, usize)> = match (qubit, clbit) {
            (Operand::Bit(q), Operand::Bit(c)) => vec![(q, c)],
            (Operand::Register(qr), Operand::Register(cr)) => {
                let (qr, cr) = (&state.qregs[qr], &state.cregs[cr]);
                if qr.size != cr.size {
                    return Err(err_at(
                        &keyword,
                        format!(
                            "cannot measure '{}' (size {}) into '{}' (size {})",
                            qr.name, qr.size, cr.name, cr.size
                        ),
                    ));
                }
                (0..qr.size)
                    .map(|i| (qr.offset + i, cr.offset + i))
                    .collect()
            },
            _ => {
                return Err(err_at(
                    &keyword,
                    "measure needs either two whole registers or two single bits",
                ))
            },
        };
        for (qubit, clbit) in pairs {
            state.measured[qubit] = true;
            state.measurements.push(Measurement { qubit, clbit });
        }
        Ok(())
    }

    fn parse_gate_application(&mut self, state: &mut State) -> Result<(), QasmError> {
        let (name, name_token) = self.expect_ident()?;
        let (num_params, num_qubits) = state
            .signature(&name)
            .ok_or_else(|| err_at(&name_token, format!("unknown gate '{name}'")))?;

        let mut params = Vec::new();
        if self.eat_symbol("(") {
            if !self.is_symbol(")") {
                loop {
                    let expr = self.parse_expr(&[])?;
                    params.push(expr.eval(&[]));
                    if !self.eat_symbol(",") {
                        break;
                    }
                }
            }
            self.expect_symbol(")")?;
        }
        if params.len() != num_params {
            return Err(err_at(
                &name_token,
                format!(
                    "gate '{name}' takes {num_params} parameter(s), but {} were given",
                    params.len()
                ),
            ));
        }
        if let Some(bad) = params.iter().find(|v| !v.is_finite()) {
            return Err(err_at(
                &name_token,
                format!("gate '{name}' has a parameter that evaluates to {bad}"),
            ));
        }

        let operands = self.parse_operand_list(state)?;
        self.expect_symbol(";")?;
        if operands.len() != num_qubits {
            return Err(err_at(
                &name_token,
                format!(
                    "gate '{name}' acts on {num_qubits} qubit(s), but {} were given",
                    operands.len()
                ),
            ));
        }

        // Registers broadcast: `h q;` applies h to every qubit of q, and
        // `cx a, b;` pairs up the elements of two equal-sized registers.
        let mut width: Option<usize> = None;
        for (operand, token) in &operands {
            if let Operand::Register(r) = operand {
                let size = state.qregs[*r].size;
                match width {
                    None => width = Some(size),
                    Some(w) if w != size => {
                        return Err(err_at(
                            token,
                            "registers used together in one gate must have the same size",
                        ))
                    },
                    _ => {},
                }
            }
        }

        for k in 0..width.unwrap_or(1) {
            let qubits: Vec<usize> = operands
                .iter()
                .map(|(operand, _)| match operand {
                    Operand::Bit(q) => *q,
                    Operand::Register(r) => state.qregs[*r].offset + k,
                })
                .collect();
            for (i, q) in qubits.iter().enumerate() {
                if qubits[..i].contains(q) {
                    return Err(err_at(
                        &name_token,
                        format!("gate '{name}' uses {} more than once", state.qubit_name(*q)),
                    ));
                }
            }
            state.apply(&name, &params, &qubits, &name_token)?;
        }
        Ok(())
    }

    fn parse_gate_definition(&mut self, state: &mut State, opaque: bool) -> Result<(), QasmError> {
        self.next();
        let (name, name_token) = self.expect_ident()?;
        if name == "U" || name == "CX" {
            return Err(err_at(
                &name_token,
                format!("'{name}' is built in and cannot be redefined"),
            ));
        }
        if let Some(existing) = state.defs.get(&name) {
            // A program may replace a standard-library gate with its own
            // definition, but not define the same gate twice itself.
            if self.in_library || !existing.from_qelib1 {
                return Err(err_at(&name_token, format!("gate '{name}' is already defined")));
            }
        }

        let mut params: Vec<String> = Vec::new();
        if self.eat_symbol("(") {
            if !self.is_symbol(")") {
                loop {
                    params.push(self.expect_ident()?.0);
                    if !self.eat_symbol(",") {
                        break;
                    }
                }
            }
            self.expect_symbol(")")?;
        }

        let mut qargs: Vec<String> = vec![self.expect_ident()?.0];
        while self.eat_symbol(",") {
            qargs.push(self.expect_ident()?.0);
        }
        for (i, q) in qargs.iter().enumerate() {
            if qargs[..i].contains(q) {
                return Err(err_at(&name_token, format!("gate '{name}' lists qubit '{q}' twice")));
            }
        }

        let mut body = Vec::new();
        if opaque {
            self.expect_symbol(";")?;
        } else {
            self.expect_symbol("{")?;
            while !self.eat_symbol("}") {
                if let Some(op) = self.parse_body_statement(state, &params, &qargs)? {
                    body.push(op);
                }
            }
        }

        state.defs.insert(
            name,
            Rc::new(GateDef {
                num_params: params.len(),
                num_qubits: qargs.len(),
                body,
                from_qelib1: self.in_library,
                opaque,
            }),
        );
        Ok(())
    }

    /// One statement inside a gate body. Returns `None` for a barrier.
    fn parse_body_statement(
        &mut self,
        state: &State,
        params: &[String],
        qargs: &[String],
    ) -> Result<Option<BodyOp>, QasmError> {
        let (name, name_token) = self.expect_ident()?;

        let lookup = |parser: &mut Parser| -> Result<usize, QasmError> {
            let (arg, token) = parser.expect_ident()?;
            if parser.is_symbol("[") {
                return Err(err_at(&token, "qubits inside a gate body cannot be indexed"));
            }
            qargs
                .iter()
                .position(|q| *q == arg)
                .ok_or_else(|| err_at(&token, format!("'{arg}' is not a qubit of this gate")))
        };

        if name == "barrier" {
            lookup(self)?;
            while self.eat_symbol(",") {
                lookup(self)?;
            }
            self.expect_symbol(";")?;
            return Ok(None);
        }

        let (num_params, num_qubits) = state.signature(&name).ok_or_else(|| {
            err_at(
                &name_token,
                format!("unknown gate '{name}' (gates must be defined before they are used)"),
            )
        })?;

        let mut exprs = Vec::new();
        if self.eat_symbol("(") {
            if !self.is_symbol(")") {
                loop {
                    exprs.push(self.parse_expr(params)?);
                    if !self.eat_symbol(",") {
                        break;
                    }
                }
            }
            self.expect_symbol(")")?;
        }
        if exprs.len() != num_params {
            return Err(err_at(
                &name_token,
                format!(
                    "gate '{name}' takes {num_params} parameter(s), but {} were given",
                    exprs.len()
                ),
            ));
        }

        let mut args = vec![lookup(self)?];
        while self.eat_symbol(",") {
            args.push(lookup(self)?);
        }
        self.expect_symbol(";")?;
        if args.len() != num_qubits {
            return Err(err_at(
                &name_token,
                format!(
                    "gate '{name}' acts on {num_qubits} qubit(s), but {} were given",
                    args.len()
                ),
            ));
        }
        for (i, a) in args.iter().enumerate() {
            if args[..i].contains(a) {
                return Err(err_at(
                    &name_token,
                    format!("gate '{name}' uses '{}' more than once", qargs[*a]),
                ));
            }
        }

        Ok(Some(BodyOp {
            name,
            params: exprs,
            args,
        }))
    }

    // Expression grammar, lowest precedence first:
    //   expr  := term (('+' | '-') term)*
    //   term  := unary (('*' | '/') unary)*
    //   unary := '-' unary | power
    //   power := atom ('^' unary)?
    /// Count one operator node of the expression being parsed.
    fn add_expr_node(&mut self) -> Result<(), QasmError> {
        self.expr_nodes += 1;
        if self.expr_nodes > MAX_EXPRESSION_NODES {
            return Err(err_at(
                self.peek(),
                format!("expression has more than {MAX_EXPRESSION_NODES} operations"),
            ));
        }
        Ok(())
    }

    fn parse_expr(&mut self, params: &[String]) -> Result<Expr, QasmError> {
        if self.expr_depth == 0 {
            self.expr_nodes = 0;
        }
        let mut lhs = self.parse_term(params)?;
        loop {
            let op = if self.eat_symbol("+") {
                BinOp::Add
            } else if self.eat_symbol("-") {
                BinOp::Sub
            } else {
                return Ok(lhs);
            };
            self.add_expr_node()?;
            let rhs = self.parse_term(params)?;
            lhs = Expr::Bin(op, Box::new(lhs), Box::new(rhs));
        }
    }

    fn parse_term(&mut self, params: &[String]) -> Result<Expr, QasmError> {
        let mut lhs = self.parse_unary(params)?;
        loop {
            let op = if self.eat_symbol("*") {
                BinOp::Mul
            } else if self.eat_symbol("/") {
                BinOp::Div
            } else {
                return Ok(lhs);
            };
            self.add_expr_node()?;
            let rhs = self.parse_unary(params)?;
            lhs = Expr::Bin(op, Box::new(lhs), Box::new(rhs));
        }
    }

    fn parse_unary(&mut self, params: &[String]) -> Result<Expr, QasmError> {
        if self.expr_depth >= MAX_EXPRESSION_DEPTH {
            return Err(err_at(
                self.peek(),
                format!("expression is nested more than {MAX_EXPRESSION_DEPTH} levels deep"),
            ));
        }
        self.expr_depth += 1;
        let result = self.parse_unary_inner(params);
        self.expr_depth -= 1;
        result
    }

    fn parse_unary_inner(&mut self, params: &[String]) -> Result<Expr, QasmError> {
        if self.eat_symbol("-") {
            self.add_expr_node()?;
            return Ok(Expr::Neg(Box::new(self.parse_unary(params)?)));
        }
        if self.eat_symbol("+") {
            return self.parse_unary(params);
        }
        let base = self.parse_atom(params)?;
        if self.eat_symbol("^") {
            self.add_expr_node()?;
            let exponent = self.parse_unary(params)?;
            return Ok(Expr::Bin(BinOp::Pow, Box::new(base), Box::new(exponent)));
        }
        Ok(base)
    }

    fn parse_atom(&mut self, params: &[String]) -> Result<Expr, QasmError> {
        let token = self.next();
        match &token.kind {
            TokenKind::Number { value, .. } => Ok(Expr::Num(*value)),
            TokenKind::Symbol("(") => {
                let inner = self.parse_expr(params)?;
                self.expect_symbol(")")?;
                Ok(inner)
            },
            TokenKind::Ident(name) if name == "pi" => Ok(Expr::Num(std::f64::consts::PI)),
            TokenKind::Ident(name) => {
                if let Some(func) = Func::from_name(name) {
                    self.add_expr_node()?;
                    self.expect_symbol("(")?;
                    let arg = self.parse_expr(params)?;
                    self.expect_symbol(")")?;
                    return Ok(Expr::Call(func, Box::new(arg)));
                }
                params
                    .iter()
                    .position(|p| p == name)
                    .map(Expr::Param)
                    .ok_or_else(|| err_at(&token, format!("unknown name '{name}' in expression")))
            },
            other => Err(err_at(
                &token,
                format!("expected a number or expression, found {}", other.describe()),
            )),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn eval(src: &str) -> f64 {
        let mut parser = Parser::new(tokenize(src).unwrap(), false);
        parser.parse_expr(&[]).unwrap().eval(&[])
    }

    #[test]
    fn expression_precedence() {
        let pi = std::f64::consts::PI;
        assert!((eval("1 + 2 * 3") - 7.0).abs() < 1e-12);
        assert!((eval("-pi/2") + pi / 2.0).abs() < 1e-12);
        assert!((eval("2^3^2") - 512.0).abs() < 1e-9);
        assert!((eval("-2^2") + 4.0).abs() < 1e-12);
        assert!((eval("2^-1") - 0.5).abs() < 1e-12);
        assert!((eval("(1+2)*3") - 9.0).abs() < 1e-12);
        assert!((eval("sqrt(4) + cos(0) + ln(exp(2))") - 5.0).abs() < 1e-12);
        assert!((eval("sin(pi/2) - tan(0)") - 1.0).abs() < 1e-12);
    }

    #[test]
    fn qelib1_parses_and_defines_the_standard_gates() {
        let mut state = State {
            defs: HashMap::new(),
            qregs: Vec::new(),
            cregs: Vec::new(),
            num_qubits: 0,
            num_clbits: 0,
            ops: Vec::new(),
            measurements: Vec::new(),
            measured: Vec::new(),
            native: true,
            qelib1_loaded: false,
            expansions: 0,
        };
        let mut parser = Parser::new(tokenize("include \"qelib1.inc\";").unwrap(), false);
        parser.parse_program(&mut state, true).unwrap();
        for name in ["u3", "cx", "ccx", "cu3", "c3x", "c4x", "rxx", "rzz", "csx"] {
            assert!(state.defs.contains_key(name), "{name} missing");
        }
        assert_eq!(state.defs["c4x"].num_qubits, 5);
        assert_eq!(state.defs["cu"].num_params, 4);
    }
}

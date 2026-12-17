//! Run-time measurement of the revm WebAssembly module against the provisional DashVM run-time
//! limits in dashpay/platform#4626 comment 5637748712: 25 million compute units per outer
//! invocation, 128 MiB of linear memory per instance, and a portable logical stack of 1 MiB across
//! at most 512 activation frames.
//!
//! Compute is Wasmtime fuel with a per-operator cost table set to the register's provisional
//! weights. Memory is the instance's linear memory after each workload, which only grows. Depth and
//! logical stack come from an instrumented copy of the module.
//!
//! Exit status: 0 when every check holds, 1 when a check fails, 2 when the program cannot start its
//! work. A limit that a workload exceeds is a measurement, reported as such, and not a failed check.

use std::collections::BTreeSet;
use std::process::ExitCode;

use revm_guest::revm::primitives::hardfork::SpecId;
use walrus::ir::{BinaryOp, Instr, InstrLocId, InstrSeqId, Value};
use walrus::{ConstExpr, ValType};
use wasmparser::{Parser, ValidPayload, Validator};
use wasmtime::{Config, Engine, Instance, Module, OperatorCost, Store, Strategy, Val, VariableOperatorCost};

const MIB: u64 = 1 << 20;
const PAGE: u64 = 65_536;
const COMPUTE_PER_CALL: i64 = 25_000_000;
const MEMORY_PER_INSTANCE: u64 = 128 * MIB;
const STACK_BYTES: u64 = MIB;
const STACK_FRAMES: u64 = 512;
/// Bytes charged per local or operand slot. No value here is wider than 64 bits.
const SLOT_BYTES: u64 = 8;

const VECTORS: &str = include_str!("../../../vectors.txt");
/// go-ethereum's gas price for each vector, in the same order.
const VECTOR_GAS: &str = include_str!("../../../vectors_gas.txt");

// ---------------------------------------------------------------------------------------------
// The register's provisional weights as a Wasmtime cost table
// ---------------------------------------------------------------------------------------------

const WEIGHT_4: &[&str] = &[
    "I32Load", "I64Load", "F32Load", "F64Load", "I32Load8S", "I32Load8U", "I32Load16S", "I32Load16U",
    "I64Load8S", "I64Load8U", "I64Load16S", "I64Load16U", "I64Load32S", "I64Load32U", "I32Store", "I64Store",
    "F32Store", "F64Store", "I32Store8", "I32Store16", "I64Store8", "I64Store16", "I64Store32", "MemoryCopy",
    "MemoryFill", "MemoryInit",
];
const WEIGHT_2: &[&str] = &["I32Mul", "I64Mul", "F32Add", "F32Sub", "F32Mul", "F64Add", "F64Sub", "F64Mul"];
const WEIGHT_8: &[&str] = &[
    "I32DivS", "I32DivU", "I32RemS", "I32RemU", "I64DivS", "I64DivU", "I64RemS", "I64RemU", "F32Div", "F64Div",
    "F32Sqrt", "F64Sqrt", "I32TruncF32S", "I32TruncF32U", "I32TruncF64S", "I32TruncF64U", "I64TruncF32S",
    "I64TruncF32U", "I64TruncF64S", "I64TruncF64U", "F32ConvertI32S", "F32ConvertI32U", "F32ConvertI64S",
    "F32ConvertI64U", "F32DemoteF64", "F64ConvertI32S", "F64ConvertI32U", "F64ConvertI64S", "F64ConvertI64U",
    "F64PromoteF32", "I32ReinterpretF32", "I64ReinterpretF64", "F32ReinterpretI32", "F64ReinterpretI64",
    "I32TruncSatF32S", "I32TruncSatF32U", "I32TruncSatF64S", "I32TruncSatF64U", "I64TruncSatF32S",
    "I64TruncSatF32U", "I64TruncSatF64S", "I64TruncSatF64U",
];
/// Operators that cost 1, each named on purpose. An operator in the module that is in none of these
/// lists fails the inventory check, so no operator falls to Wasmtime's default cost unseen.
/// Else and End, which Wasmtime never charges, so the table leaves them at 0.
const WEIGHT_0: &[&str] = &["Else", "End"];
const WEIGHT_1: &[&str] = &[
    "Unreachable", "Nop", "Block", "Loop", "If", "Br", "BrIf", "BrTable", "Return", "Call",
    "CallIndirect", "Drop", "Select", "TypedSelect", "LocalGet", "LocalSet", "LocalTee", "GlobalGet",
    "GlobalSet", "MemorySize", "MemoryGrow", "I32Const", "I64Const", "F32Const", "F64Const",
    "I32Eqz", "I32Eq", "I32Ne", "I32LtS", "I32LtU", "I32GtS", "I32GtU", "I32LeS", "I32LeU", "I32GeS", "I32GeU",
    "I64Eqz", "I64Eq", "I64Ne", "I64LtS", "I64LtU", "I64GtS", "I64GtU", "I64LeS", "I64LeU", "I64GeS", "I64GeU",
    "F32Eq", "F32Ne", "F32Lt", "F32Gt", "F32Le", "F32Ge", "F64Eq", "F64Ne", "F64Lt", "F64Gt", "F64Le", "F64Ge",
    "I32Clz", "I32Ctz", "I32Popcnt", "I32Add", "I32Sub", "I32And", "I32Or", "I32Xor", "I32Shl", "I32ShrS",
    "I32ShrU", "I32Rotl", "I32Rotr", "I64Clz", "I64Ctz", "I64Popcnt", "I64Add", "I64Sub", "I64And", "I64Or",
    "I64Xor", "I64Shl", "I64ShrS", "I64ShrU", "I64Rotl", "I64Rotr", "F32Abs", "F32Neg", "F32Ceil", "F32Floor",
    "F32Trunc", "F32Nearest", "F32Min", "F32Max", "F32Copysign", "F64Abs", "F64Neg", "F64Ceil", "F64Floor",
    "F64Trunc", "F64Nearest", "F64Min", "F64Max", "F64Copysign", "I32WrapI64", "I64ExtendI32S", "I64ExtendI32U",
    "I32Extend8S", "I32Extend16S", "I64Extend8S", "I64Extend16S", "I64Extend32S",
];

/// The register's weights: simple and control operations 1 unit, integer multiply and float add and
/// multiply 2, loads and stores 4, divide and remainder, float divide and square root, and
/// conversions 8. Where the register is silent: block, loop, drop, nop, return and unreachable cost 1
/// like other control operations (Wasmtime never charges else or end), subtraction is weighted as
/// addition, integer width changes and sign extension are simple, float min, max, abs and rounding
/// are simple, and memory.copy, memory.fill and memory.init cost 4 like a load or store, with the
/// bytes they move counted separately because the register gives no per-byte rate.
fn register_costs(per_byte: u8) -> OperatorCost {
    let mut c = OperatorCost::new();
    for v in [&mut c.Nop, &mut c.Drop, &mut c.Block, &mut c.Loop, &mut c.Unreachable, &mut c.Return] {
        *v = 1;
    }
    for v in [
        &mut c.I32Load, &mut c.I64Load, &mut c.F32Load, &mut c.F64Load, &mut c.I32Load8S, &mut c.I32Load8U,
        &mut c.I32Load16S, &mut c.I32Load16U, &mut c.I64Load8S, &mut c.I64Load8U, &mut c.I64Load16S,
        &mut c.I64Load16U, &mut c.I64Load32S, &mut c.I64Load32U, &mut c.I32Store, &mut c.I64Store,
        &mut c.F32Store, &mut c.F64Store, &mut c.I32Store8, &mut c.I32Store16, &mut c.I64Store8,
        &mut c.I64Store16, &mut c.I64Store32, &mut c.MemoryCopy, &mut c.MemoryFill, &mut c.MemoryInit,
    ] {
        *v = 4;
    }
    for v in [&mut c.I32Mul, &mut c.I64Mul, &mut c.F32Add, &mut c.F32Sub, &mut c.F32Mul, &mut c.F64Add,
              &mut c.F64Sub, &mut c.F64Mul] {
        *v = 2;
    }
    for v in [
        &mut c.I32DivS, &mut c.I32DivU, &mut c.I32RemS, &mut c.I32RemU, &mut c.I64DivS, &mut c.I64DivU,
        &mut c.I64RemS, &mut c.I64RemU, &mut c.F32Div, &mut c.F64Div, &mut c.F32Sqrt, &mut c.F64Sqrt,
        &mut c.I32TruncF32S, &mut c.I32TruncF32U, &mut c.I32TruncF64S, &mut c.I32TruncF64U,
        &mut c.I64TruncF32S, &mut c.I64TruncF32U, &mut c.I64TruncF64S, &mut c.I64TruncF64U,
        &mut c.F32ConvertI32S, &mut c.F32ConvertI32U, &mut c.F32ConvertI64S, &mut c.F32ConvertI64U,
        &mut c.F32DemoteF64, &mut c.F64ConvertI32S, &mut c.F64ConvertI32U, &mut c.F64ConvertI64S,
        &mut c.F64ConvertI64U, &mut c.F64PromoteF32, &mut c.I32ReinterpretF32, &mut c.I64ReinterpretF64,
        &mut c.F32ReinterpretI32, &mut c.F64ReinterpretI64, &mut c.I32TruncSatF32S, &mut c.I32TruncSatF32U,
        &mut c.I32TruncSatF64S, &mut c.I32TruncSatF64U, &mut c.I64TruncSatF32S, &mut c.I64TruncSatF32U,
        &mut c.I64TruncSatF64S, &mut c.I64TruncSatF64U,
    ] {
        *v = 8;
    }
    c.variable = VariableOperatorCost {
        memory_copy_per_byte: per_byte,
        memory_fill_per_byte: per_byte,
        memory_init_per_byte: per_byte,
        memory_grow_per_page: 0,
        table_copy_per_element: 0,
        table_fill_per_element: 0,
        table_init_per_element: 0,
        table_grow_per_element: 0,
        array_copy_per_element: 0,
        array_fill_per_element: 0,
        array_new_data_per_element: 0,
        array_init_data_per_element: 0,
        array_new_elem_per_element: 0,
        array_init_elem_per_element: 0,
        array_new_default_per_element: 0,
        array_new_per_element: 0,
    };
    c
}

fn engine(cost: Option<OperatorCost>) -> wasmtime::Result<Engine> {
    let mut config = Config::new();
    config.strategy(Strategy::Cranelift);
    config.cranelift_nan_canonicalization(true);
    config.wasm_simd(false);
    config.wasm_relaxed_simd(false);
    config.wasm_threads(false);
    config.wasm_memory64(false);
    config.wasm_multi_memory(false);
    config.consume_fuel(cost.is_some());
    if let Some(c) = cost {
        config.operator_cost(c);
    }
    Engine::new(&config)
}

fn op_name<T: std::fmt::Debug>(op: &T) -> String {
    let text = format!("{op:?}");
    text.split(|c: char| c == ' ' || c == '{' || c == '(').next().unwrap_or("").to_string()
}

/// The weight an operator name should have, from the lists, or None if no list names it.
fn listed_weight(name: &str) -> Option<i64> {
    [(WEIGHT_0, 0), (WEIGHT_1, 1), (WEIGHT_2, 2), (WEIGHT_4, 4), (WEIGHT_8, 8)]
        .iter()
        .find(|(list, _)| list.contains(&name))
        .map(|(_, w)| *w)
}

/// Every distinct operator in the module's function bodies, checked against the configured table:
/// each must be named in a list, and the table must charge it exactly that list's weight. Returns the
/// number of distinct operators and a description of every mismatch.
fn check_inventory(bytes: &[u8]) -> Result<(usize, Vec<String>), String> {
    use wasmparser_wasmtime as wp;
    let table = register_costs(0);
    let mut seen = BTreeSet::new();
    let mut problems = Vec::new();
    for payload in wp::Parser::new(0).parse_all(bytes) {
        if let wp::Payload::CodeSectionEntry(body) = payload.map_err(|e| e.to_string())? {
            let mut ops = body.get_operators_reader().map_err(|e| e.to_string())?;
            while !ops.eof() {
                let op = ops.read().map_err(|e| e.to_string())?;
                let name = op_name(&op);
                if seen.insert(name.clone()) {
                    match listed_weight(&name) {
                        None => problems.push(format!("{name} in no list")),
                        Some(w) if table.cost(&op) != w => {
                            problems.push(format!("{name} listed {w}, table charges {}", table.cost(&op)))
                        }
                        Some(_) => {}
                    }
                }
            }
        }
    }
    Ok((seen.len(), problems))
}

// ---------------------------------------------------------------------------------------------
// Frame sizes and the depth instrumentation
// ---------------------------------------------------------------------------------------------

/// Per defined function in module order: its slots (parameters, declared locals and the deepest
/// operand stack, from the validator's own count of the operand stack after every operator) and its
/// parameter count, which instrument_depth checks against walrus's view of the same function.
fn frame_slots(bytes: &[u8]) -> Result<Vec<(u64, usize)>, String> {
    let mut validator = Validator::new();
    let mut frames = Vec::new();
    for payload in Parser::new(0).parse_all(bytes) {
        let payload = payload.map_err(|e| e.to_string())?;
        if let ValidPayload::Func(func, body) = validator.payload(&payload).map_err(|e| e.to_string())? {
            let mut fv = func.into_validator(Default::default());
            let params = fv.len_locals() as usize;
            let mut locals = body.get_locals_reader().map_err(|e| e.to_string())?;
            for _ in 0..locals.get_count() {
                let offset = locals.original_position() as u64;
                let (count, ty) = locals.read().map_err(|e| e.to_string())?;
                fv.define_locals(offset, count, ty).map_err(|e| e.to_string())?;
            }
            let mut ops = body.get_operators_reader().map_err(|e| e.to_string())?;
            let mut deepest = 0u32;
            while !ops.eof() {
                let offset = ops.original_position() as u64;
                let op = ops.read().map_err(|e| e.to_string())?;
                fv.op(offset, &op).map_err(|e| e.to_string())?;
                deepest = deepest.max(fv.operand_stack_height());
            }
            frames.push((fv.len_locals() as u64 + deepest as u64, params));
        }
    }
    Ok(frames)
}

/// A copy of the module that tracks call depth, logical stack bytes and function entries. Each
/// function adds one to the depth and its frame to the logical total on entry, keeps its own values in
/// two new locals, and puts them back after every call returns, so no exit path inside the module
/// needs handling. A return to the host leaves its values behind, so the host resets the globals
/// immediately before each measured call. walrus gives every function its id in module index order
/// when it parses the code section, so iter_local runs in the same order as frame_slots, and the
/// fixture check with unequal frames would catch a mismatch.
fn instrument_depth(bytes: &[u8], frames: &[(u64, usize)]) -> Result<Vec<u8>, String> {
    let mut m = walrus::Module::from_buffer(bytes).map_err(|e| e.to_string())?;
    let zero = || ConstExpr::Value(Value::I64(0));
    let depth = m.globals.add_local(ValType::I64, true, false, zero());
    let depth_max = m.globals.add_local(ValType::I64, true, false, zero());
    let logical = m.globals.add_local(ValType::I64, true, false, zero());
    let logical_max = m.globals.add_local(ValType::I64, true, false, zero());
    let entries = m.globals.add_local(ValType::I64, true, false, zero());
    for (name, g) in [("rt_depth", depth), ("rt_depth_max", depth_max), ("rt_logical", logical),
                      ("rt_logical_max", logical_max), ("rt_entries", entries)] {
        m.exports.add(name, g);
    }
    let ids: Vec<_> = m.funcs.iter_local().map(|(id, _)| id).collect();
    if ids.len() != frames.len() {
        return Err(format!("{} functions in walrus, {} validated", ids.len(), frames.len()));
    }
    for (i, id) in ids.iter().enumerate() {
        let d = m.locals.add(ValType::I64);
        let l = m.locals.add(ValType::I64);
        let frame = (frames[i].0 * SLOT_BYTES) as i64;
        let lf = m.funcs.get_mut(*id).kind.unwrap_local_mut();
        if lf.args.len() != frames[i].1 {
            return Err(format!("function {i} has {} parameters in walrus and {} in wasmparser", lf.args.len(),
                               frames[i].1));
        }
        let mut seqs: Vec<InstrSeqId> = vec![lf.entry_block()];
        let mut i_seq = 0;
        while i_seq < seqs.len() {
            let mut nested = Vec::new();
            for (ins, _) in &lf.block(seqs[i_seq]).instrs {
                match ins {
                    Instr::Block(b) => nested.push(b.seq),
                    Instr::Loop(b) => nested.push(b.seq),
                    Instr::IfElse(b) => {
                        nested.push(b.consequent);
                        nested.push(b.alternative);
                    }
                    _ => {}
                }
            }
            seqs.extend(nested);
            i_seq += 1;
        }
        let at = |ins: Instr| (ins, InstrLocId::default());
        for seq in &seqs {
            let old = std::mem::take(&mut lf.block_mut(*seq).instrs);
            let mut new = Vec::with_capacity(old.len());
            for (ins, loc) in old {
                let is_call = matches!(ins, Instr::Call(_) | Instr::CallIndirect(_));
                new.push((ins, loc));
                if is_call {
                    new.push(at(Instr::LocalGet(walrus::ir::LocalGet { local: d })));
                    new.push(at(Instr::GlobalSet(walrus::ir::GlobalSet { global: depth })));
                    new.push(at(Instr::LocalGet(walrus::ir::LocalGet { local: l })));
                    new.push(at(Instr::GlobalSet(walrus::ir::GlobalSet { global: logical })));
                }
            }
            lf.block_mut(*seq).instrs = new;
        }
        let gg = |g| at(Instr::GlobalGet(walrus::ir::GlobalGet { global: g }));
        let gs = |g| at(Instr::GlobalSet(walrus::ir::GlobalSet { global: g }));
        let lg = |x| at(Instr::LocalGet(walrus::ir::LocalGet { local: x }));
        let lt = |x| at(Instr::LocalTee(walrus::ir::LocalTee { local: x }));
        let k = |v: i64| at(Instr::Const(walrus::ir::Const { value: Value::I64(v) }));
        let op = |o| at(Instr::Binop(walrus::ir::Binop { op: o }));
        let sel = || at(Instr::Select(walrus::ir::Select { ty: None }));
        let mut prologue = vec![
            gg(depth), k(1), op(BinaryOp::I64Add), lt(d), gs(depth),
            gg(logical), k(frame), op(BinaryOp::I64Add), lt(l), gs(logical),
            lg(d), gg(depth_max), lg(d), gg(depth_max), op(BinaryOp::I64GtU), sel(), gs(depth_max),
            lg(l), gg(logical_max), lg(l), gg(logical_max), op(BinaryOp::I64GtU), sel(), gs(logical_max),
            gg(entries), k(1), op(BinaryOp::I64Add), gs(entries),
        ];
        let entry = lf.entry_block();
        let body = std::mem::take(&mut lf.block_mut(entry).instrs);
        prologue.extend(body);
        lf.block_mut(entry).instrs = prologue;
    }
    Ok(m.emit_wasm())
}

// ---------------------------------------------------------------------------------------------
// Running the module
// ---------------------------------------------------------------------------------------------

struct Guest {
    store: Store<()>,
    instance: Instance,
    fuel: bool,
    instrumented: bool,
}

const COUNTERS: [&str; 5] = ["rt_depth", "rt_depth_max", "rt_logical", "rt_logical_max", "rt_entries"];

impl Guest {
    fn new(engine: &Engine, module: &Module, fuel: bool, instrumented: bool) -> Result<Self, String> {
        let mut store = Store::new(engine, ());
        if fuel {
            store.set_fuel(u64::MAX / 2).map_err(|e| e.to_string())?;
        }
        let instance = Instance::new(&mut store, module, &[]).map_err(|e| format!("instantiation: {e:#}"))?;
        Ok(Guest { store, instance, fuel, instrumented })
    }

    fn fuel_left(&self) -> Result<u64, String> {
        self.store.get_fuel().map_err(|e| format!("reading fuel: {e}"))
    }

    fn reset(&mut self) -> Result<(), String> {
        for name in COUNTERS {
            let g = self.instance.get_global(&mut self.store, name).ok_or(format!("no global {name}"))?;
            g.set(&mut self.store, Val::I64(0)).map_err(|e| e.to_string())?;
        }
        Ok(())
    }

    fn global(&mut self, name: &str) -> Result<i64, String> {
        let g = self.instance.get_global(&mut self.store, name).ok_or(format!("no global {name}"))?;
        g.get(&mut self.store).i64().ok_or(format!("{name} is not i64"))
    }

    /// Write the inputs, then run evm_run alone. Returns its result and, for a metered instance, the
    /// fuel it used. An instrumented instance has its counters reset after the inputs are written,
    /// so the allocation calls before evm_run leave nothing in them.
    fn run(&mut self, spec: u8, code: &[u8], data: &[u8]) -> Result<(Vec<u8>, Option<u64>), String> {
        let e = |x: wasmtime::Error| format!("{x:#}");
        let alloc = self.instance.get_typed_func::<u32, u32>(&mut self.store, "guest_alloc").map_err(e)?;
        let run = self.instance.get_typed_func::<(u32, u32, u32, u32, u32), u64>(&mut self.store, "evm_run").map_err(e)?;
        let memory = self.instance.get_memory(&mut self.store, "memory").ok_or("no memory export")?;
        let code_ptr = alloc.call(&mut self.store, code.len() as u32).map_err(e)?;
        memory.write(&mut self.store, code_ptr as usize, code).map_err(|x| x.to_string())?;
        let data_ptr = alloc.call(&mut self.store, data.len() as u32).map_err(e)?;
        memory.write(&mut self.store, data_ptr as usize, data).map_err(|x| x.to_string())?;
        if self.instrumented {
            self.reset()?;
        }
        let before = if self.fuel { Some(self.fuel_left()?) } else { None };
        let packed = run.call(&mut self.store, (spec as u32, code_ptr, code.len() as u32, data_ptr, data.len() as u32)).map_err(e)?;
        let used = match before {
            Some(b) => Some(b.checked_sub(self.fuel_left()?).ok_or("fuel went up during a call")?),
            None => None,
        };
        let (ptr, len) = ((packed >> 32) as usize, (packed & 0xffff_ffff) as usize);
        let mut out = vec![0u8; len];
        memory.read(&self.store, ptr, &mut out).map_err(|x| x.to_string())?;
        Ok((out, used))
    }

    fn memory_bytes(&mut self) -> Result<u64, String> {
        let memory = self.instance.get_memory(&mut self.store, "memory").ok_or("no memory export")?;
        Ok(memory.size(&self.store) * PAGE)
    }
}

// ---------------------------------------------------------------------------------------------
// Workloads
// ---------------------------------------------------------------------------------------------

fn hex(s: &str) -> Result<Vec<u8>, String> {
    let s: String = s.chars().filter(|c| !c.is_whitespace()).collect();
    if s == "-" {
        return Ok(Vec::new());
    }
    if s.len() % 2 != 0 {
        return Err(format!("odd-length hex {s:.20}"));
    }
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).map_err(|e| e.to_string())).collect()
}

fn word(n: u64) -> Vec<u8> {
    let mut w = vec![0u8; 32];
    w[24..].copy_from_slice(&n.to_be_bytes());
    w
}

/// Calls the precompile whose address is the first calldata word with the rest of the calldata, and
/// returns the precompile's output followed by one byte, 1 if the call succeeded and 0 if not.
const CALLER_CODE: &str = "6020360380602060003760006000826000600035 5afa3d600060003e3d533d60010160 00f3";

/// An arithmetic loop of n iterations, 45 gas each (MUL, ADD, SUB, DUP, SWAP, JUMPI).
fn arith_loop(n: u32) -> String {
    format!("62{:06x}5b600760030260050150600190038060045750 00", n)
}

/// n SSTOREs to fresh slots, 22,132 gas each.
fn storage_loop(n: u16) -> String {
    format!("61{:04x}5b80805560019003806003575000", n)
}

/// One 32 KiB memory expansion, then n KECCAK256 passes over 32 KiB.
fn keccak_loop(n: u8) -> String {
    format!("6001617fe05260{:02x}5b61800060002050600190038060085750 00", n)
}

/// One MSTORE that expands EVM memory to `bytes`.
fn memory_expand(bytes: u32) -> String {
    format!("600162{:06x}5200", bytes - 32)
}

/// Calls itself with the calldata word minus one until it reaches zero, discarding each CALL's
/// result, so the chain ends where the 63/64 gas rule leaves too little gas or at the word.
const SELF_CALL: &str = "6000358015601e57600190036000526000600060206000600030 5af15000 5b00";

/// Calls itself like SELF_CALL, but each level first expands its own EVM memory to `bytes`, so many
/// frames hold memory at once.
fn self_call_with_memory(bytes: u32) -> String {
    format!("6000358015602557600162{:06x}5260019003600052600060006020600060003 05af150005b00", bytes - 32)
}

/// What a workload's result must be.
enum Expect {
    /// The transaction succeeds. Used where the workload has no inner result to check.
    Success,
    /// The transaction succeeds and the inner call returns this flag and output.
    Inner { flag: u8, output: Vec<u8> },
}

struct Workload {
    label: String,
    code: Vec<u8>,
    data: Vec<u8>,
    expect: Expect,
    /// For a precompile call's baseline, the index of the precompile call it belongs to.
    baseline_of: Option<usize>,
    /// For a precompile call, go-ethereum's gas price for the vector.
    gas_price: Option<u64>,
}

fn workloads() -> Result<Vec<Workload>, String> {
    let mut w = Vec::new();
    let plain = |label: String, code: &str, data: Vec<u8>| -> Result<Workload, String> {
        Ok(Workload { label, code: hex(code)?, data, expect: Expect::Success, baseline_of: None, gas_price: None })
    };
    w.push(plain("STOP only".into(), "00", vec![])?);
    for n in [1_000u32, 10_000, 100_000] {
        w.push(plain(format!("arithmetic loop x{n}"), &arith_loop(n), vec![])?);
    }
    for n in [10u16, 100, 500] {
        w.push(plain(format!("SSTORE to fresh slots x{n}"), &storage_loop(n), vec![])?);
    }
    for n in [10u8, 100, 250] {
        w.push(plain(format!("KECCAK256 of 32 KiB x{n}"), &keccak_loop(n), vec![])?);
    }
    for kib in [256u32, 1024, 2048] {
        w.push(plain(format!("EVM memory expanded to {kib} KiB"), &memory_expand(kib * 1024), vec![])?);
    }
    for levels in [256u64, 512, 1024] {
        w.push(plain(format!("self-call, {levels} levels asked for"), SELF_CALL, word(levels))?);
    }
    for kib in [64u32, 256] {
        w.push(plain(format!("self-call, {kib} KiB of EVM memory per level"), &self_call_with_memory(kib * 1024),
                     word(1024))?);
    }
    // Precompile calls with go-ethereum's vectors, each followed by the same input sent to an empty
    // account, which must succeed with no output.
    let prices: Vec<&str> = VECTOR_GAS.lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty()).collect();
    let vectors: Vec<&str> = VECTORS.lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty()).collect();
    if prices.len() != vectors.len() {
        return Err(format!("{} vectors but {} gas prices", vectors.len(), prices.len()));
    }
    for (line, price) in vectors.iter().zip(&prices) {
        let f: Vec<&str> = line.split_whitespace().collect();
        let p: Vec<&str> = price.split_whitespace().collect();
        if f.len() != 5 || p.len() != 4 || p[..3] != f[..3] {
            return Err(format!("gas line {price:.60} does not match vector {line:.60}"));
        }
        let gas_price = Some(p[3].parse::<u64>().map_err(|e| e.to_string())?);
        let address = u64::from_str_radix(f[0].trim_start_matches("0x"), 16).map_err(|e| e.to_string())?;
        let input = hex(f[4])?;
        let mut data = word(address);
        data.extend_from_slice(&input);
        let mut empty = word(0x99);
        empty.extend_from_slice(&input);
        w.push(Workload { label: format!("precompile {:#x} {} {:.36}", address, f[1], f[2]), code: hex(CALLER_CODE)?,
                          data, expect: Expect::Inner { flag: 1, output: hex(f[3])? }, baseline_of: None, gas_price });
        let index = w.len() - 1;
        w.push(Workload { label: "  empty-account baseline".into(), code: hex(CALLER_CODE)?, data: empty,
                          expect: Expect::Inner { flag: 1, output: vec![] }, baseline_of: Some(index), gas_price: None });
    }
    Ok(w)
}

// ---------------------------------------------------------------------------------------------
// Checks
// ---------------------------------------------------------------------------------------------

struct Checks {
    failed: u32,
}

impl Checks {
    fn require(&mut self, what: &str, ok: bool, detail: &str) {
        if !ok {
            self.failed += 1;
        }
        println!("CHECK {:<62} {}  {}", what, if ok { "holds" } else { "FAILS" }, detail);
    }
}

/// Fuel for calling `func` in `wat` under the register's table.
fn fuel_of(wat: &str, func: &str, arg: Option<i32>, per_byte: u8) -> Result<u64, String> {
    let eng = engine(Some(register_costs(per_byte))).map_err(|e| e.to_string())?;
    let module = Module::new(&eng, wat).map_err(|e| e.to_string())?;
    let mut store = Store::new(&eng, ());
    store.set_fuel(1_000_000_000).map_err(|e| e.to_string())?;
    let instance = Instance::new(&mut store, &module, &[]).map_err(|e| e.to_string())?;
    let before = store.get_fuel().map_err(|e| e.to_string())?;
    match arg {
        Some(a) => instance.get_typed_func::<i32, ()>(&mut store, func).map_err(|e| e.to_string())?
            .call(&mut store, a).map_err(|e| e.to_string())?,
        None => instance.get_typed_func::<(), ()>(&mut store, func).map_err(|e| e.to_string())?
            .call(&mut store, ()).map_err(|e| e.to_string())?,
    }
    Ok(before - store.get_fuel().map_err(|e| e.to_string())?)
}

/// The cost table checked on modules whose cost is worked out by hand. Wasmtime charges 1 on every
/// function entry whatever the table says (its func_environ.rs starts each function's count at 1 so
/// that empty functions cost something), which the first check shows on an empty function. Each
/// family probe then runs one operator between constant pushes (1 each) and, where it leaves a
/// value, a drop (1), so its cost is 1 + constants + weight + drop. The worked loop runs local.get,
/// i64.const, i64.mul, i64.const, i64.div_u, local.set, i32.const, local.get, i64.store, i32.const,
/// i64.load, drop, local.get, i32.const, i32.sub, local.tee and br_if, which the register weights at
/// 1+1+2+1+8+1+1+1+4+1+4+1+1+1+1+1+1 = 31 per iteration, plus 1 for the loop, 7 after it (three
/// i32.const and a memory.fill of 100 bytes), 1 for the entry, and 100 when bytes are charged.
fn check_cost_table(c: &mut Checks) -> Result<(), String> {
    let empty = fuel_of(r#"(module (func (export "e")))"#, "e", None, 0)?;
    c.require("an empty function costs exactly the entry charge", empty == 1, &format!("fuel {empty}"));
    // (body, constants pushed, weight, drop)
    let probes: [(&str, u64, u64, u64); 24] = [
        ("i32.const 0 i32.load", 1, 4, 1), ("i32.const 0 i64.load", 1, 4, 1), ("i32.const 0 f64.load", 1, 4, 1),
        ("i32.const 0 i64.load32_u", 1, 4, 1), ("i32.const 0 i32.const 1 i32.store", 2, 4, 0),
        ("i32.const 0 i64.const 1 i64.store8", 2, 4, 0), ("i32.const 3 i32.const 5 i32.mul", 2, 2, 1),
        ("i64.const 3 i64.const 5 i64.mul", 2, 2, 1), ("f64.const 3 f64.const 5 f64.add", 2, 2, 1),
        ("f64.const 3 f64.const 5 f64.sub", 2, 2, 1), ("f32.const 3 f32.const 5 f32.mul", 2, 2, 1),
        ("i32.const 7 i32.const 3 i32.div_u", 2, 8, 1), ("i64.const 7 i64.const 3 i64.rem_s", 2, 8, 1),
        ("f64.const 7 f64.const 3 f64.div", 2, 8, 1), ("f32.const 9 f32.sqrt", 1, 8, 1),
        ("f64.const 3.5 i32.trunc_f64_s", 1, 8, 1), ("i64.const 3 f64.convert_i64_u", 1, 8, 1),
        ("f64.const 3 i64.reinterpret_f64", 1, 8, 1), ("f32.const 3.5 i32.trunc_sat_f32_s", 1, 8, 1),
        ("i64.const 3 i32.wrap_i64", 1, 1, 1), ("i32.const 3 i64.extend_i32_s", 1, 1, 1),
        ("i32.const 3 i32.extend8_s", 1, 1, 1), ("i32.const 0 i32.const 64 i32.const 100 memory.copy", 3, 4, 0),
        ("i32.const 0 i32.const 0 i32.const 100 memory.fill", 3, 4, 0),
    ];
    let mut wrong = Vec::new();
    for (body, consts, weight, drop) in probes {
        let wat = format!(r#"(module (memory 1) (func (export "p") {body} {}))"#, if drop == 1 { "drop" } else { "" });
        let used = fuel_of(&wat, "p", None, 0)?;
        let expected = 1 + consts + weight + drop;
        if used != expected {
            wrong.push(format!("{body} fuel {used} not {expected}"));
        }
    }
    // Byte-moving operators with and without a charge of 1 per byte: memory.copy and memory.fill of
    // 100 bytes, and memory.init of an 8-byte passive data segment.
    let byte_probes: [(&str, u64); 3] = [("i32.const 0 i32.const 64 i32.const 100 memory.copy", 100),
                                         ("i32.const 0 i32.const 0 i32.const 100 memory.fill", 100),
                                         ("i32.const 0 i32.const 0 i32.const 8 memory.init $d", 8)];
    for (body, moved) in byte_probes {
        let wat = format!(r#"(module (memory 1) (data $d "abcdefgh") (func (export "p") {body}))"#);
        for per_byte in [0u8, 1] {
            let used = fuel_of(&wat, "p", None, per_byte)?;
            let expected = 1 + 3 + 4 + moved * per_byte as u64;
            if used != expected {
                wrong.push(format!("{body} with {per_byte} per byte, fuel {used} not {expected}"));
            }
        }
    }
    c.require("each weighted family costs its register weight, bytes priced when asked", wrong.is_empty(),
              &if wrong.is_empty() { format!("{} probes", probes.len() + 2 * byte_probes.len()) } else { wrong.join(", ") });
    let wat = r#"(module (memory 1)
      (func (export "t") (param $n i32) (local $acc i64)
        (loop $l
          local.get $acc i64.const 3 i64.mul i64.const 7 i64.div_u local.set $acc
          i32.const 0 local.get $acc i64.store
          i32.const 0 i64.load drop
          local.get $n i32.const 1 i32.sub local.tee $n
          br_if $l)
        i32.const 0 i32.const 0 i32.const 100 memory.fill))"#;
    for (per_byte, n, expected) in [(0u8, 1000i32, 1 + 1 + 31 * 1000 + 7), (1, 1000, 1 + 1 + 31 * 1000 + 7 + 100),
                                    (0, 1, 1 + 1 + 31 + 7)] {
        let used = fuel_of(wat, "t", Some(n), per_byte)?;
        c.require(&format!("cost table on the worked loop, n={n}, bytes charged {per_byte}"), used == expected as u64,
                  &format!("fuel {used}, worked out {expected}"));
    }
    Ok(())
}

/// The depth instrumentation checked on a module whose answer is known. Frames in module order are
/// $leaf 3 slots (two locals, one deep), $b 6 (four locals, two deep), $c 12 (eleven locals, one deep)
/// and $top 9 (one parameter, six locals, two deep). Each function is called from the host on its own,
/// so leaf alone gives its frame, c alone its frame, b its frame plus leaf's, and top the larger of
/// top, b and leaf (18 slots) and top and c (21 slots). Any frames paired with the wrong functions
/// change at least one of these. $b calls leaf through call_indirect before calling it directly, so a
/// missing restore after call_indirect would make b reach depth 3 instead of 2. top runs twice with a
/// reset before each call, as the measurement does.
fn check_depth_fixture(c: &mut Checks) -> Result<(), String> {
    let wat = r#"(module
      (type $t (func (result i64)))
      (table 1 funcref) (elem (i32.const 0) $leaf)
      (func $leaf (export "leaf") (result i64) (local i64 i64) i64.const 1)
      (func $b (export "b") (result i64) (local i64 i64 i64 i64) i32.const 0 call_indirect (type $t) call $leaf i64.add)
      (func $c (export "c") (result i64) (local i64 i64 i64 i64 i64 i64 i64 i64 i64 i64 i64) i64.const 2)
      (func $top (export "top") (param i32) (result i64) (local i64 i64 i64 i64 i64 i64) call $b call $c i64.add))"#;
    let bytes = wat::parse_str(wat).map_err(|e| e.to_string())?;
    let frames = frame_slots(&bytes)?;
    c.require("fixture frame sizes worked out by hand", frames == vec![(3, 0), (6, 0), (12, 0), (9, 1)],
              &format!("{frames:?}"));
    let instrumented = instrument_depth(&bytes, &frames)?;
    let eng = engine(None).map_err(|e| e.to_string())?;
    let module = Module::new(&eng, &instrumented).map_err(|e| e.to_string())?;
    let mut g = Guest::new(&eng, &module, false, true)?;
    let mut seen = Vec::new();
    for name in ["leaf", "c", "b", "top", "top"] {
        g.reset()?;
        let value = if name == "top" {
            let f = g.instance.get_typed_func::<i32, i64>(&mut g.store, name).map_err(|e| e.to_string())?;
            f.call(&mut g.store, 0).map_err(|e| e.to_string())?
        } else {
            let f = g.instance.get_typed_func::<(), i64>(&mut g.store, name).map_err(|e| e.to_string())?;
            f.call(&mut g.store, ()).map_err(|e| e.to_string())?
        };
        seen.push((value, g.global("rt_depth_max")?, g.global("rt_logical_max")?, g.global("rt_entries")?));
    }
    let expected = vec![(1, 1, 24, 1), (2, 1, 96, 1), (2, 2, 72, 3), (4, 3, 168, 5), (4, 3, 168, 5)];
    c.require("fixture depth, logical bytes and entries for leaf, c, b and top twice", seen == expected,
              &format!("(value, depth, bytes, entries) {seen:?}"));
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 2 {
        eprintln!("usage: runtime MODULE.wasm");
        return ExitCode::from(2);
    }
    match measure(&args[1]) {
        Ok(0) => {
            println!("RESULT all checks hold");
            ExitCode::SUCCESS
        }
        Ok(n) => {
            println!("RESULT {n} checks failed");
            ExitCode::from(1)
        }
        Err(e) => {
            println!("RESULT could not run: {e}");
            ExitCode::from(2)
        }
    }
}

struct Row {
    gas: u64,
    units: i64,
    entries: i64,
    moved: i64,
}

fn measure(path: &str) -> Result<u32, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("cannot read {path}: {e}"))?;
    let mut c = Checks { failed: 0 };
    println!("--- the cost table and the instrumentation");
    check_cost_table(&mut c)?;
    check_depth_fixture(&mut c)?;
    let (kinds, problems) = check_inventory(&bytes)?;
    c.require("every operator in the module is listed and charged its listed weight", problems.is_empty(),
              &format!("{kinds} kinds used, problems {problems:?}"));

    let frames = frame_slots(&bytes)?;
    let largest = frames.iter().map(|f| f.0).max().unwrap_or(0);
    println!("INFO  {} functions, largest frame {} slots ({} bytes at {} per slot)", frames.len(), largest,
             largest * SLOT_BYTES, SLOT_BYTES);
    let instrumented = instrument_depth(&bytes, &frames)?;
    let weighted = engine(Some(register_costs(0))).map_err(|e| e.to_string())?;
    let weighted_bytes = engine(Some(register_costs(1))).map_err(|e| e.to_string())?;
    let plain = engine(None).map_err(|e| e.to_string())?;
    let m_weighted = Module::new(&weighted, &bytes).map_err(|e| format!("{e:#}"))?;
    let m_bytes = Module::new(&weighted_bytes, &bytes).map_err(|e| format!("{e:#}"))?;
    let m_depth = Module::new(&plain, &instrumented).map_err(|e| format!("instrumented module refused: {e:#}"))?;

    println!("--- workloads under OSAKA with a 16 million gas limit, each in fresh instances");
    println!("{:<56} {:>6} {:>10} {:>13} {:>10} {:>9} {:>11} {:>6} {:>7}", "workload", "status", "EVM gas", "units",
             "entries", "bytes", "memory", "depth", "stack");
    let list = workloads()?;
    let mut rows: Vec<Row> = Vec::new();
    let (mut max_mem, mut max_depth, mut max_stack, mut max_mem_label) = (0u64, 0i64, 0i64, String::new());
    let mut bad = Vec::new();
    for w in &list {
        let spec = SpecId::OSAKA as u8;
        let mut a = Guest::new(&weighted, &m_weighted, true, false)?;
        let (out_a, units) = a.run(spec, &w.code, &w.data)?;
        let units = units.ok_or("a metered run returned no fuel")? as i64;
        let memory = a.memory_bytes()?;
        let mut b = Guest::new(&weighted_bytes, &m_bytes, true, false)?;
        let (out_b, with_bytes) = b.run(spec, &w.code, &w.data)?;
        let with_bytes = with_bytes.ok_or("a metered run returned no fuel")? as i64;
        let mut d = Guest::new(&plain, &m_depth, false, true)?;
        let (out_d, _) = d.run(spec, &w.code, &w.data)?;
        let (depth, stack, entries) = (d.global("rt_depth_max")?, d.global("rt_logical_max")?, d.global("rt_entries")?);
        let native = revm_guest::run(spec, &w.code, &w.data);
        let status = out_a.first().copied().unwrap_or(255);
        let gas = out_a.get(1..9).map(|g| u64::from_le_bytes(g.try_into().unwrap())).unwrap_or(0);
        let moved = with_bytes - units;
        println!("{:<56} {:>6} {:>10} {:>13} {:>10} {:>9} {:>11} {:>6} {:>7}", w.label, status, gas, units, entries,
                 moved, memory, depth, stack);
        let same = out_a == native && out_b == native && out_d == native;
        let expected = match &w.expect {
            Expect::Success => status == revm_guest::SUCCESS,
            Expect::Inner { flag, output } => {
                status == revm_guest::SUCCESS && out_a.len() >= 10 && out_a[out_a.len() - 1] == *flag
                    && out_a[9..out_a.len() - 1] == output[..]
            }
        };
        if !same || !expected || moved < 0 || depth < 1 {
            bad.push(format!("{} (status {status}, expected result {expected}, same as native {same}, bytes {moved})",
                             w.label.trim()));
        }
        rows.push(Row { gas, units, entries, moved });
        if memory > max_mem {
            max_mem = memory;
            max_mem_label = w.label.clone();
        }
        max_depth = max_depth.max(depth);
        max_stack = max_stack.max(stack);
    }
    c.require("every workload gave its expected result and matched native revm", bad.is_empty(),
              &format!("{} workloads, failing {bad:?}", list.len()));

    println!("--- EVM work per call");
    let find = |label: &str| list.iter().position(|w| w.label == label).ok_or(format!("no workload {label}"));
    let stop = &rows[find("STOP only")?];
    println!("INFO  fixed cost of a call (STOP only): {} units, {} function entries, {:.2}% of the {COMPUTE_PER_CALL}-unit budget",
             stop.units, stop.entries, 100.0 * stop.units as f64 / COMPUTE_PER_CALL as f64);
    // Each series runs one loop at three sizes. Rates come from the two upper sizes. Arithmetic and
    // hashing cost the same per iteration at every size, so their two rates must agree, which checks
    // that the fixed cost really drops out. Storage writes grow slightly dearer as the map grows, so
    // both of its rates are reported and not compared.
    let series: [(&str, [&str; 3], bool); 3] = [
        ("arithmetic loop", ["arithmetic loop x1000", "arithmetic loop x10000", "arithmetic loop x100000"], true),
        ("SSTORE to fresh slots", ["SSTORE to fresh slots x10", "SSTORE to fresh slots x100", "SSTORE to fresh slots x500"], false),
        ("KECCAK256 of 32 KiB", ["KECCAK256 of 32 KiB x10", "KECCAK256 of 32 KiB x100", "KECCAK256 of 32 KiB x250"], true),
    ];
    let mut rates_ok = true;
    for (name, labels, linear) in series {
        let r: Vec<&Row> = labels.iter().map(|l| find(l).map(|i| &rows[i])).collect::<Result<_, _>>()?;
        let rate = |a: &Row, b: &Row| -> Option<(f64, i64)> {
            let (dg, du) = (b.gas as i64 - a.gas as i64, b.units - a.units);
            (dg > 0 && du > 0).then(|| (du as f64 / dg as f64, dg))
        };
        let (Some((low, _)), Some((per_gas, dg))) = (rate(r[0], r[1]), rate(r[1], r[2])) else {
            rates_ok = false;
            println!("MIX {name}: not increasing, no rate given");
            continue;
        };
        if linear && (low - per_gas).abs() > 0.01 * per_gas {
            rates_ok = false;
        }
        let per_gas_no_entry = ((r[2].units - r[2].entries) - (r[1].units - r[1].entries)) as f64 / dg as f64;
        let projection = if linear {
            format!("Linear projection from that rate: about {:.0} gas per call",
                    (COMPUTE_PER_CALL - stop.units) as f64 / per_gas)
        } else {
            "The rate rises with size, so no projection is given".to_string()
        };
        println!("MIX {name}: {per_gas:.2} units per EVM gas between {} and {} gas ({low:.2} between the two smaller \
                  runs, {per_gas_no_entry:.2} without the entry charge), {:.3} bytes moved per gas. {projection}; the \
                  largest run measured used {} gas and {} units",
                 r[1].gas, r[2].gas, (r[2].moved - r[1].moved) as f64 / dg as f64, r[2].gas, r[2].units);
    }
    c.require("every rate comes from rising gas and units, arithmetic and hashing agree at both sizes", rates_ok, "");
    println!("{:<56} {:>12} {:>12} {:>9} {:>10} {:>9} {:>8}", "precompile", "whole call", "incremental", "geth gas",
             "incr./gas", "call %", "");
    let (mut worst, mut over) = ((0i64, String::new()), 0u32);
    for (i, w) in list.iter().enumerate() {
        if let Some(of) = w.baseline_of {
            let whole = rows[of].units;
            let incremental = rows[of].units - rows[i].units;
            let price = list[of].gas_price.unwrap_or(0);
            if whole > worst.0 {
                worst = (whole, list[of].label.clone());
            }
            if whole > COMPUTE_PER_CALL {
                over += 1;
            }
            let per_gas = if price == 0 { "n/a".to_string() } else { format!("{:.1}", incremental as f64 / price as f64) };
            println!("PRECOMPILE {:<45} {:>12} {:>12} {:>9} {:>10} {:>9.1} {:>8}",
                     list[of].label.trim_start_matches("precompile "), whole, incremental, price, per_gas,
                     100.0 * whole as f64 / COMPUTE_PER_CALL as f64,
                     if whole > COMPUTE_PER_CALL { "EXCEEDS" } else { "within" });
        }
    }
    println!("INFO  {over} precompile calls exceed one call's budget as whole calls");

    println!("--- against the provisional run-time limits");
    let line = |what: &str, value: u64, limit: u64| {
        println!("LIMIT {:<56} {:>12} of {:>12}  {:>8.2}%  {}", what, value, limit, 100.0 * value as f64 / limit as f64,
                 if value <= limit { "within" } else { "EXCEEDED" });
    };
    line("compute units, fixed cost of one call", stop.units as u64, COMPUTE_PER_CALL as u64);
    line(&format!("compute units, costliest precompile call ({:.24})", worst.1.trim_start_matches("precompile ")),
         worst.0 as u64, COMPUTE_PER_CALL as u64);
    line("linear memory, bytes, largest workload", max_mem, MEMORY_PER_INSTANCE);
    println!("INFO  largest memory came from {}", max_mem_label.trim());
    line("activation frames, deepest", max_depth as u64, STACK_FRAMES);
    line("logical stack bytes, deepest", max_stack as u64, STACK_BYTES);
    Ok(c.failed)
}

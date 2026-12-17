//! Measure a revm WebAssembly module against the provisional DashVM admission limits, then compile
//! and run it under Wasmtime with Cranelift and check every result.
//!
//! Limits are the "Provisional measurement starting values" of the DashVM shared allocation
//! register, dashpay/platform#4626 comment 5637748712 (2026-09-11). They are starting proposals, not
//! fixed protocol constants.
//!
//! Exit status: 0 when every check holds, 1 when a check fails (including a module Wasmtime refuses or
//! that fails while running), 2 when the program cannot start its work.
//!
//! Counting conventions, shared with count_ops.py:
//! - "operators" counts every instruction in every function body, including each body's final `end`.
//!   Constant expressions in globals, element and data segments are not counted.
//! - "nesting" is the deepest stack of block, loop and if frames, not counting the function's own.
//! - "block leaders" is one for the function entry plus one for every loop, if, else, end, branch,
//!   return, unreachable and call. Any convention that starts basic blocks only at the entry, at branch
//!   targets, and after branches, returns and calls yields at most this many blocks.
//! - "float operators" counts every non-SIMD instruction whose name mentions F32 or F64, which covers
//!   float loads, stores, constants, arithmetic, conversions, reinterpretations and truncations.

use std::collections::BTreeMap;
use std::process::ExitCode;
use std::time::Instant;

use revm_guest::revm::primitives::hardfork::SpecId;
use wasmparser::{CompositeInnerType, Operator, Parser, Payload, RefType, TypeRef, ValType};
use wasmtime::{Config, Engine, Instance, Module, Store, Strategy};

const MIB: u64 = 1024 * 1024;
const PAGE: u64 = 65_536;

/// go-ethereum's precompile vectors, chosen by select_vectors.py.
const VECTORS: &str = include_str!("../../vectors.txt");

#[derive(Default, Clone)]
struct FuncStats {
    operators: u64,
    params: u32,
    locals: u64,
    max_nesting: u32,
    leaders: u64,
}

#[derive(Default)]
struct ModuleStats {
    bytes: u64,
    custom_bytes: u64,
    types: u32,
    float_types: u32,
    func_params: Vec<u32>, // parameter count by type index, 0 for a non-function type
    imports: Vec<String>,
    imported_funcs: u32,
    local_func_types: Vec<u32>,
    tables: Vec<(u64, Option<u64>, bool, bool)>, // (initial, maximum, funcref, table64)
    memories: Vec<(u64, Option<u64>, bool, bool)>, // (initial pages, maximum pages, memory64, shared)
    exports: u32,
    data_bytes: u64,
    funcs: Vec<FuncStats>,
    op_names: BTreeMap<String, u64>,
    multi_value_blocks: u64,
}

fn op_name(op: &Operator) -> String {
    let text = format!("{op:?}");
    text.split(|c: char| c == ' ' || c == '{' || c == '(').next().unwrap_or("").to_string()
}

fn is_simd(name: &str) -> bool {
    ["V128", "I8x16", "I16x8", "I32x4", "I64x2", "F32x4", "F64x2"].iter().any(|p| name.starts_with(p))
}

fn is_float(name: &str) -> bool {
    (name.contains("F32") || name.contains("F64")) && !is_simd(name)
}

/// An unsigned LEB128 value and the number of bytes it occupies.
fn uleb(bytes: &[u8]) -> Result<(u64, usize), String> {
    let mut value = 0u64;
    for (i, b) in bytes.iter().enumerate().take(10) {
        value |= ((b & 0x7f) as u64) << (7 * i);
        if b & 0x80 == 0 {
            return Ok((value, i + 1));
        }
    }
    Err("malformed LEB128".into())
}

/// The encoded size of every custom section, header included, read from the section headers so that
/// a padded size field is counted as written.
fn custom_section_bytes(bytes: &[u8]) -> Result<u64, String> {
    let (mut pos, mut total) = (8usize, 0u64);
    while pos < bytes.len() {
        let start = pos;
        let id = bytes[pos];
        let (size, n) = uleb(&bytes[pos + 1..])?;
        let end = (pos + 1 + n).checked_add(size as usize).filter(|e| *e <= bytes.len())
            .ok_or("a section runs past the end of the module")?;
        if id == 0 {
            total += (end - start) as u64;
        }
        pos = end;
    }
    Ok(total)
}

fn analyze(bytes: &[u8]) -> Result<ModuleStats, String> {
    let mut s = ModuleStats { bytes: bytes.len() as u64, ..Default::default() };
    s.custom_bytes = custom_section_bytes(bytes)?;
    let mut func_index = 0usize;
    for payload in Parser::new(0).parse_all(bytes) {
        match payload.map_err(|e| e.to_string())? {
            Payload::TypeSection(reader) => {
                for group in reader {
                    for sub in group.map_err(|e| e.to_string())?.into_types() {
                        s.types += 1;
                        match &sub.composite_type.inner {
                            CompositeInnerType::Func(f) => {
                                s.func_params.push(f.params().len() as u32);
                                if f.params().iter().chain(f.results()).any(|t| matches!(t, ValType::F32 | ValType::F64)) {
                                    s.float_types += 1;
                                }
                            }
                            _ => s.func_params.push(0),
                        }
                    }
                }
            }
            Payload::ImportSection(reader) => {
                for import in reader.into_imports() {
                    let import = import.map_err(|e| e.to_string())?;
                    if matches!(import.ty, TypeRef::Func(_)) {
                        s.imported_funcs += 1;
                    }
                    s.imports.push(format!("{}::{}", import.module, import.name));
                }
            }
            Payload::FunctionSection(reader) => {
                for ty in reader {
                    s.local_func_types.push(ty.map_err(|e| e.to_string())?);
                }
            }
            Payload::TableSection(reader) => {
                for table in reader {
                    let t = table.map_err(|e| e.to_string())?.ty;
                    s.tables.push((t.initial, t.maximum, t.element_type == RefType::FUNCREF, t.table64));
                }
            }
            Payload::MemorySection(reader) => {
                for memory in reader {
                    let m = memory.map_err(|e| e.to_string())?;
                    s.memories.push((m.initial, m.maximum, m.memory64, m.shared));
                }
            }
            Payload::ExportSection(reader) => {
                for export in reader {
                    export.map_err(|e| e.to_string())?;
                    s.exports += 1;
                }
            }
            Payload::DataSection(reader) => {
                for data in reader {
                    s.data_bytes += data.map_err(|e| e.to_string())?.data.len() as u64;
                }
            }
            Payload::CodeSectionEntry(body) => {
                let type_index = *s.local_func_types.get(func_index).ok_or("more bodies than functions")?;
                func_index += 1;
                let mut f = FuncStats {
                    params: s.func_params.get(type_index as usize).copied().unwrap_or(0),
                    leaders: 1,
                    ..Default::default()
                };
                for local in body.get_locals_reader().map_err(|e| e.to_string())? {
                    f.locals += local.map_err(|e| e.to_string())?.0 as u64;
                }
                let mut depth: u32 = 0;
                let mut reader = body.get_operators_reader().map_err(|e| e.to_string())?;
                while !reader.eof() {
                    let op = reader.read().map_err(|e| e.to_string())?;
                    f.operators += 1;
                    if matches!(op, Operator::Loop { .. } | Operator::If { .. } | Operator::Else | Operator::End
                        | Operator::Br { .. } | Operator::BrIf { .. } | Operator::BrTable { .. }
                        | Operator::Return | Operator::Unreachable | Operator::Call { .. }
                        | Operator::CallIndirect { .. } | Operator::ReturnCall { .. }
                        | Operator::ReturnCallIndirect { .. }) {
                        f.leaders += 1;
                    }
                    match &op {
                        Operator::Block { blockty } | Operator::Loop { blockty } | Operator::If { blockty } => {
                            depth += 1;
                            f.max_nesting = f.max_nesting.max(depth);
                            if let wasmparser::BlockType::FuncType(_) = blockty {
                                s.multi_value_blocks += 1;
                            }
                        }
                        Operator::End => depth = depth.saturating_sub(1),
                        _ => {}
                    }
                    *s.op_names.entry(op_name(&op)).or_insert(0) += 1;
                }
                s.funcs.push(f);
            }
            _ => {}
        }
    }
    if s.funcs.len() != s.local_func_types.len() {
        return Err("function and code section counts differ".into());
    }
    Ok(s)
}

struct Checks {
    failed: u32,
}

impl Checks {
    fn limit(&mut self, what: &str, value: u64, limit: u64) {
        let ok = value <= limit;
        if !ok {
            self.failed += 1;
        }
        println!("LIMIT {:<52} {:>12} of {:>12}  {:>6.2}%  {}", what, value, limit,
                 100.0 * value as f64 / limit as f64, if ok { "within" } else { "EXCEEDED" });
    }
    fn require(&mut self, what: &str, ok: bool, detail: &str) {
        if !ok {
            self.failed += 1;
        }
        println!("CHECK {:<52} {}  {}", what, if ok { "holds" } else { "FAILS" }, detail);
    }
}

fn engine(fuel: bool) -> wasmtime::Result<Engine> {
    let mut config = Config::new();
    config.strategy(Strategy::Cranelift);
    config.cranelift_nan_canonicalization(true);
    config.wasm_simd(false);
    config.wasm_relaxed_simd(false);
    config.wasm_threads(false);
    config.wasm_memory64(false);
    config.wasm_multi_memory(false);
    config.consume_fuel(fuel);
    Engine::new(&config)
}

/// The anchor program. It stores 42 in slot 1 and reads it back, hashes zero bytes, and sums 1 to 100
/// in a loop, returning the three 32-byte words. Each expected value is known independently of revm.
const ANCHOR: &str = "602a6001556001546000526000600020602052600060645b8091019060019003806017575060405260606000f3";

/// Calls the precompile whose address is the first calldata word, passing the rest of the calldata,
/// and returns the precompile's output followed by one byte, 1 if the call succeeded and 0 if not.
const CALLER_CODE: &str = "6020360380602060003760006000826000600035 5afa3d600060003e3d533d60010160 00f3";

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

struct Guest {
    store: Store<()>,
    instance: Instance,
}

impl Guest {
    fn call(&mut self, spec: u8, code: &[u8], data: &[u8]) -> wasmtime::Result<Vec<u8>> {
        let alloc = self.instance.get_typed_func::<u32, u32>(&mut self.store, "guest_alloc")?;
        let run = self.instance.get_typed_func::<(u32, u32, u32, u32, u32), u64>(&mut self.store, "evm_run")?;
        let memory = self.instance.get_memory(&mut self.store, "memory").ok_or_else(|| wasmtime::Error::msg("no memory export"))?;
        let code_ptr = alloc.call(&mut self.store, code.len() as u32)?;
        memory.write(&mut self.store, code_ptr as usize, code)?;
        let data_ptr = alloc.call(&mut self.store, data.len() as u32)?;
        memory.write(&mut self.store, data_ptr as usize, data)?;
        let packed = run.call(&mut self.store, (spec as u32, code_ptr, code.len() as u32, data_ptr, data.len() as u32))?;
        let (ptr, len) = ((packed >> 32) as usize, (packed & 0xffff_ffff) as usize);
        let mut out = vec![0u8; len];
        memory.read(&self.store, ptr, &mut out)?;
        Ok(out)
    }

    /// Run a call and return its result with the fuel it consumed.
    fn call_metered(&mut self, spec: u8, code: &[u8], data: &[u8]) -> Result<(Vec<u8>, u64), String> {
        let before = self.store.get_fuel().map_err(|e| e.to_string())?;
        let out = self.call(spec, code, data).map_err(|e| format!("{e:#}"))?;
        let used = before - self.store.get_fuel().map_err(|e| e.to_string())?;
        Ok((out, used))
    }
}

/// One precompile call: the hardfork, the address, the input, and the inner call's expected success
/// flag and output.
struct Case {
    label: String,
    spec: SpecId,
    address: u64,
    input: Vec<u8>,
    flag: u8,
    output: Vec<u8>,
}

fn cases() -> Result<Vec<Case>, String> {
    let mut cases = vec![
        // Values computable without any EVM implementation.
        Case { label: "sha256 of empty input".into(), spec: SpecId::OSAKA, address: 2, input: vec![], flag: 1,
               output: hex("e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855")? },
        Case { label: "ripemd160 of empty input".into(), spec: SpecId::OSAKA, address: 3, input: vec![], flag: 1,
               output: hex("0000000000000000000000009c1185a5c5e9fc54612808977ee8f548b2258d31")? },
        Case { label: "identity".into(), spec: SpecId::OSAKA, address: 4, input: b"abc".to_vec(), flag: 1,
               output: b"abc".to_vec() },
        // A malformed KZG input must fail where the precompile exists.
        Case { label: "kzg point evaluation, 191 bytes".into(), spec: SpecId::OSAKA, address: 10,
               input: vec![0u8; 191], flag: 0, output: vec![] },
    ];
    let mut kzg_valid = None;
    let mut p256_valid = None;
    for line in VECTORS.lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty()) {
        let f: Vec<&str> = line.split_whitespace().collect();
        if f.len() != 5 {
            return Err(format!("malformed vector line {line:.60}"));
        }
        let address = u64::from_str_radix(f[0].trim_start_matches("0x"), 16).map_err(|e| e.to_string())?;
        let (input, output) = (hex(f[4])?, hex(f[3])?);
        if f[1] == "pointEvaluation" && kzg_valid.is_none() {
            kzg_valid = Some((input.clone(), output.clone()));
        }
        if f[1] == "p256Verify" && f[2] == "CallP256Verify" {
            p256_valid = Some((input.clone(), output.clone()));
        }
        cases.push(Case { label: format!("{} {}", f[1], f[2]), spec: SpecId::OSAKA, address, input, flag: 1, output });
    }
    // Activation controls. Before its hardfork the address is an empty account, which answers a call
    // with success and no output. A working precompile answers the same valid input differently.
    let (kzg_in, kzg_out) = kzg_valid.ok_or("no pointEvaluation vector")?;
    let (p256_in, _) = p256_valid.ok_or("no CallP256Verify vector")?;
    cases.push(Case { label: "kzg valid proof under SHANGHAI, absent".into(), spec: SpecId::SHANGHAI, address: 10,
                      input: kzg_in.clone(), flag: 1, output: vec![] });
    // The same proof with the claimed value y changed in its last byte (input byte 95) no longer
    // satisfies the pairing equation, so a verifier must refuse it.
    let mut kzg_wrong = kzg_in.clone();
    kzg_wrong[95] ^= 1;
    cases.push(Case { label: "kzg valid proof under CANCUN, present".into(), spec: SpecId::CANCUN, address: 10,
                      input: kzg_in, flag: 1, output: kzg_out });
    cases.push(Case { label: "kzg proof with y altered, refused".into(), spec: SpecId::CANCUN, address: 10,
                      input: kzg_wrong, flag: 0, output: vec![] });
    cases.push(Case { label: "p256 valid signature under PRAGUE, absent".into(), spec: SpecId::PRAGUE, address: 0x100,
                      input: p256_in, flag: 1, output: vec![] });
    Ok(cases)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 2 {
        eprintln!("usage: revm-size-host MODULE.wasm");
        return ExitCode::from(2);
    }
    let bytes = match std::fs::read(&args[1]) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("cannot read {}: {e}", args[1]);
            return ExitCode::from(2);
        }
    };
    match measure(&bytes) {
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

fn measure(bytes: &[u8]) -> Result<u32, String> {
    let s = analyze(bytes)?;
    let mut c = Checks { failed: 0 };

    println!("MODULE bytes {} (custom sections {}), data segments {} bytes", s.bytes, s.custom_bytes, s.data_bytes);
    let total_ops: u64 = s.funcs.iter().map(|f| f.operators).sum();
    let max = |key: fn(&FuncStats) -> u64| s.funcs.iter().map(key).max().unwrap_or(0);

    println!("--- canonical code and compilation complexity");
    c.limit("module bytes, as built", s.bytes, 16 * MIB);
    c.limit("module bytes, custom sections removed", s.bytes - s.custom_bytes, 16 * MIB);
    c.limit("decoded operators, all function bodies", total_ops, 2_000_000);
    c.limit("operators in the largest function", max(|f| f.operators), 100_000);
    c.limit("block leaders in a function (bounds basic blocks)", max(|f| f.leaders), 4_096);
    c.limit("structural nesting", max(|f| f.max_nesting as u64), 512);

    println!("--- module structure");
    c.limit("functions, imported and defined", (s.imported_funcs as usize + s.funcs.len()) as u64, 50_000);
    c.limit("types", s.types as u64, 10_000);
    c.limit("parameters in a defined function", max(|f| f.params as u64), 128);
    c.limit("declared locals in a function", max(|f| f.locals), 1_024);
    c.limit("parameters plus locals in a function", max(|f| f.params as u64 + f.locals), 1_024);
    c.limit("exports", s.exports as u64, 1_024);

    println!("--- memory and table shape");
    let memory_ok = s.memories.len() == 1 && !s.memories[0].2 && !s.memories[0].3;
    c.require("exactly one memory, 32-bit and not shared", memory_ok, &format!("{:?}", s.memories));
    if let Some((initial, maximum, ..)) = s.memories.first() {
        c.limit("declared initial memory, bytes, against 16 MiB", initial * PAGE, 16 * MIB);
        match maximum {
            Some(m) => c.limit("declared maximum memory, bytes", m * PAGE, 128 * MIB),
            None => println!("INFO  no declared memory maximum, so the 128 MiB ceiling rests on the host, not tested here"),
        }
    }
    c.require("at most one table", s.tables.len() <= 1, &format!("{:?}", s.tables));
    for (initial, maximum, funcref, table64) in &s.tables {
        c.require("table holds function references, 32-bit index", *funcref && !*table64, "");
        c.limit("table entries, initial", *initial, 65_536);
        match maximum {
            Some(m) => c.limit("table entries, maximum", *m, 65_536),
            None => c.require("table has a declared maximum", false, "none"),
        }
    }

    println!("--- features and host interface");
    let simd: u64 = s.op_names.iter().filter(|(n, _)| is_simd(n)).map(|(_, k)| k).sum();
    c.require("no SIMD operators", simd == 0, &format!("{simd} found"));
    c.require("no imports", s.imports.is_empty(), &format!("{:?}", s.imports));
    let float: BTreeMap<&String, &u64> = s.op_names.iter().filter(|(n, _)| is_float(n)).collect();
    println!("INFO  float operators {} {:?}, function types with a float value {}",
             float.values().copied().sum::<u64>(), float, s.float_types);
    let count = |names: &[&str]| -> u64 { names.iter().map(|n| s.op_names.get(*n).copied().unwrap_or(0)).sum() };
    println!("INFO  bulk-memory operators {}", count(&["MemoryCopy", "MemoryFill", "MemoryInit", "DataDrop", "TableCopy", "TableInit", "ElemDrop"]));
    println!("INFO  sign-extension operators {}", count(&["I32Extend8S", "I32Extend16S", "I64Extend8S", "I64Extend16S", "I64Extend32S"]));
    println!("INFO  reference-type operators {}", count(&["RefNull", "RefIsNull", "RefFunc", "TableGet", "TableSet", "TableGrow", "TableSize", "TableFill", "TypedSelect"]));
    println!("INFO  multi-value blocks with a type index {}", s.multi_value_blocks);

    let deploy_credits = 100_000 + 20 * s.bytes + 5 * total_ops;
    println!("INFO  provisional deployment validation price {} credits = {:.8} DASH", deploy_credits, deploy_credits as f64 / 1e11);

    println!("--- Wasmtime 51.0.1 with Cranelift, SIMD off, NaN canonicalization on");
    let mut compiled = Vec::new();
    for fuel in [false, true] {
        let engine = engine(fuel).map_err(|e| e.to_string())?;
        let started = Instant::now();
        let module = match Module::new(&engine, bytes) {
            Ok(m) => m,
            Err(e) => {
                c.require("Wasmtime validated and compiled it", false, &format!("{e:#}"));
                return Ok(c.failed);
            }
        };
        let seconds = started.elapsed().as_secs_f64();
        let artifact = module.serialize().map_err(|e| e.to_string())?.len() as u64;
        println!("INFO  compiled with fuel {}: {:.2} s, artifact {} bytes ({:.2} MiB)", fuel, seconds, artifact, artifact as f64 / MIB as f64);
        compiled.push((engine, module));
    }

    println!("--- execution, every result checked against its expected value and revm built natively");
    let (engine, module) = &compiled[1];
    // An error from here on is a failure of the module (a refused instantiation, a trap), so it is
    // recorded as a failed check and the failures already counted keep their exit status.
    if let Err(e) = execute(&mut c, engine, module) {
        c.require("execution ran to completion", false, &e);
    }
    Ok(c.failed)
}

fn execute(c: &mut Checks, engine: &Engine, module: &Module) -> Result<(), String> {
    let mut store = Store::new(engine, ());
    store.set_fuel(u64::MAX / 2).map_err(|e| e.to_string())?;
    let instance = Instance::new(&mut store, module, &[]).map_err(|e| format!("instantiation: {e:#}"))?;
    let mut guest = Guest { store, instance };

    let anchor = hex(ANCHOR)?;
    let mut expected = word(42);
    expected.extend(hex("c5d2460186f7233c927e7db2dcc703c0e500b653ca82273b7bfad8045d85a470")?);
    expected.extend(word(5050));
    let mut anchor_fuel = 0;
    for spec in [SpecId::FRONTIER, SpecId::CANCUN, SpecId::OSAKA] {
        let (wasm, fuel) = guest.call_metered(spec as u8, &anchor, &[])?;
        let native = revm_guest::run(spec as u8, &anchor, &[]);
        let ok = wasm.len() >= 9 && wasm[0] == revm_guest::SUCCESS && wasm[9..] == expected[..] && wasm == native;
        let gas = wasm.get(1..9).map(|g| u64::from_le_bytes(g.try_into().unwrap())).unwrap_or(0);
        c.require(&format!("anchor program under {spec:?}"), ok,
                  &format!("status {:?}, gas {}, fuel {}, same as native {}", wasm.first(), gas, fuel, wasm == native));
        if !ok && wasm.len() > 9 {
            println!("INFO  output {}", String::from_utf8_lossy(&wasm[9..]));
        }
        anchor_fuel = fuel;
    }
    let (stop, stop_fuel) = guest.call_metered(SpecId::OSAKA as u8, &[0x00], &[])?;
    c.require("STOP-only control under OSAKA", stop.len() == 9 && stop[0] == revm_guest::SUCCESS
              && stop == revm_guest::run(SpecId::OSAKA as u8, &[0x00], &[]), &format!("fuel {stop_fuel}"));
    println!("INFO  fuel under OSAKA, anchor {} and STOP-only control {}, the control being {:.0}% of the anchor",
             anchor_fuel, stop_fuel, 100.0 * stop_fuel as f64 / anchor_fuel as f64);

    let caller = hex(CALLER_CODE)?;
    for case in cases()? {
        let mut data = word(case.address);
        data.extend_from_slice(&case.input);
        let wasm = guest.call(case.spec as u8, &caller, &data).map_err(|e| format!("{}: {e:#}", case.label))?;
        let native = revm_guest::run(case.spec as u8, &caller, &data);
        let ran = wasm.len() >= 10 && wasm[0] == revm_guest::SUCCESS;
        let (out, flag) = if ran { (&wasm[9..wasm.len() - 1], wasm[wasm.len() - 1]) } else { (&wasm[..0], u8::MAX) };
        let ok = ran && wasm == native && flag == case.flag && out == &case.output[..];
        c.require(&format!("precompile {:#x} {:.40}", case.address, case.label), ok,
                  &format!("flag {flag} (expected {}), {} output bytes (expected {}), same as native {}",
                           case.flag, out.len(), case.output.len(), wasm == native));
        if !ran && wasm.len() > 9 {
            println!("INFO  output {}", String::from_utf8_lossy(&wasm[9..]));
        }
    }
    Ok(())
}

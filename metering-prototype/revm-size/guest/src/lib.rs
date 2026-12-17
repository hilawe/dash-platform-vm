//! revm packaged as a contract-shaped WebAssembly module, for measuring it against the provisional
//! DashVM admission limits (dashpay/platform#4626, comment 5637748712).
//!
//! One entry point runs a transaction against a single contract account in an in-memory database. The
//! hardfork is chosen at run time, which keeps every hardfork's instruction tables and precompiles
//! reachable. The caller, the target and a plain call transaction are fixed and the database cannot
//! fail, so link-time optimization may still remove code that a production guest would keep.
//!
//! The same `run` function is built natively by the host program, which compares the two results.

pub use revm;

use revm::{
    context::{
        result::{ExecutionResult, Output},
        Context, TxEnv,
    },
    database::{CacheDB, EmptyDB},
    primitives::{hardfork::SpecId, Address, Bytes, TxKind, U256},
    state::{AccountInfo, Bytecode},
    ExecuteEvm, MainBuilder, MainContext,
};

/// The account holding the code under test.
pub const TARGET: Address = Address::new([0x10; 20]);
/// The account sending the transaction.
pub const CALLER: Address = Address::new([0x20; 20]);

/// Result status, the first byte of every result.
pub const SUCCESS: u8 = 0;
pub const REVERT: u8 = 1;
pub const HALT: u8 = 2;
pub const INVALID: u8 = 3;
pub const BAD_SPEC: u8 = 4;

/// Run `data` as a call to `code` under hardfork `spec` (revm's `SpecId` number).
///
/// Returns one status byte, then the gas used as eight little-endian bytes, then the output. A
/// transaction revm refuses before execution returns `INVALID` with the error's text as output.
pub fn run(spec: u8, code: &[u8], data: &[u8]) -> Vec<u8> {
    let Some(spec) = SpecId::try_from_u8(spec) else {
        return vec![BAD_SPEC];
    };
    let bytecode = Bytecode::new_raw(Bytes::copy_from_slice(code));
    let mut db = CacheDB::<EmptyDB>::default();
    db.insert_account_info(
        TARGET,
        AccountInfo {
            nonce: 1,
            code_hash: bytecode.hash_slow(),
            code: Some(bytecode),
            ..Default::default()
        },
    );
    db.insert_account_info(CALLER, AccountInfo { balance: U256::MAX, ..Default::default() });

    let mut evm = Context::mainnet()
        .with_db(db)
        .modify_cfg_chained(|cfg| cfg.spec = spec)
        .build_mainnet();
    let tx = match TxEnv::builder()
        .caller(CALLER)
        .kind(TxKind::Call(TARGET))
        .data(Bytes::copy_from_slice(data))
        // Osaka caps a transaction's gas at 2^24 (EIP-7825), so stay below it for every hardfork.
        .gas_limit(16_000_000)
        .build()
    {
        Ok(tx) => tx,
        Err(err) => return encode(INVALID, 0, format!("{err:?}").as_bytes()),
    };
    match evm.transact(tx) {
        Ok(outcome) => {
            let gas_used = outcome.result.tx_gas_used();
            match outcome.result {
                ExecutionResult::Success { output, .. } => {
                    let bytes = match output {
                        Output::Call(bytes) => bytes,
                        Output::Create(bytes, _) => bytes,
                    };
                    encode(SUCCESS, gas_used, &bytes)
                }
                ExecutionResult::Revert { output, .. } => encode(REVERT, gas_used, &output),
                ExecutionResult::Halt { reason, .. } => {
                    encode(HALT, gas_used, format!("{reason:?}").as_bytes())
                }
            }
        }
        Err(err) => encode(INVALID, 0, format!("{err:?}").as_bytes()),
    }
}

fn encode(status: u8, gas_used: u64, output: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(9 + output.len());
    out.push(status);
    out.extend_from_slice(&gas_used.to_le_bytes());
    out.extend_from_slice(output);
    out
}

/// The WebAssembly interface. Pointers and lengths are 32-bit offsets into the module's memory.
/// Buffers are never freed, which is acceptable for a measurement harness that makes a few dozen calls.
#[cfg(target_arch = "wasm32")]
mod abi {
    /// Reserve `len` bytes for the host to write into, and return their offset.
    #[no_mangle]
    pub extern "C" fn guest_alloc(len: u32) -> u32 {
        let mut buffer = Vec::<u8>::with_capacity(len as usize);
        let ptr = buffer.as_mut_ptr();
        core::mem::forget(buffer);
        ptr as u32
    }

    /// Run the call and return the result's offset in the high 32 bits and its length in the low 32.
    #[no_mangle]
    pub extern "C" fn evm_run(spec: u32, code_ptr: u32, code_len: u32, data_ptr: u32, data_len: u32) -> u64 {
        let code = unsafe { core::slice::from_raw_parts(code_ptr as *const u8, code_len as usize) };
        let data = unsafe { core::slice::from_raw_parts(data_ptr as *const u8, data_len as usize) };
        let out = match u8::try_from(spec) {
            Ok(spec) => super::run(spec, code, data),
            Err(_) => vec![super::BAD_SPEC],
        }
        .into_boxed_slice();
        let len = out.len() as u64;
        let ptr = Box::into_raw(out) as *mut u8 as u32 as u64;
        (ptr << 32) | len
    }
}

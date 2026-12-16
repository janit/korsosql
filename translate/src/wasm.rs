use std::cell::RefCell;

use serde::Serialize;

use crate::{
    run_spedescript, strongest_effect, translate_as, Effect, Error, SpedeError, SpedeRun, Step,
};

thread_local! {
    static RESULT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

#[derive(Serialize)]
#[serde(untagged)]
enum Reply {
    Ok {
        ok: bool,
        effect: Effect,
        steps: Vec<Step>,
    },
    Failed {
        ok: bool,
        error: Error,
    },
}

#[no_mangle]
pub extern "C" fn korso_alloc(len: usize) -> *mut u8 {
    let mut buffer = Vec::<u8>::with_capacity(len);
    let pointer = buffer.as_mut_ptr();
    std::mem::forget(buffer);
    pointer
}

#[no_mangle]
pub unsafe extern "C" fn korso_free(pointer: *mut u8, len: usize) {
    drop(Vec::from_raw_parts(pointer, 0, len));
}

#[no_mangle]
pub unsafe extern "C" fn korso_translate(
    source: *const u8,
    source_len: usize,
    now: *const u8,
    now_len: usize,
    owner: *const u8,
    owner_len: usize,
) -> usize {
    let text = |pointer: *const u8, len: usize| {
        String::from_utf8_lossy(std::slice::from_raw_parts(pointer, len)).into_owned()
    };
    let source = text(source, source_len);
    let now = (now_len > 0).then(|| text(now, now_len));
    let owner = (owner_len > 0).then(|| text(owner, owner_len));
    let reply = match translate_as(&source, now.as_deref(), owner.as_deref()) {
        Ok(steps) => Reply::Ok {
            ok: true,
            effect: strongest_effect(&steps),
            steps,
        },
        Err(error) => Reply::Failed { ok: false, error },
    };
    let json = serde_json::to_vec(&reply).unwrap_or_else(|e| {
        format!("{{\"ok\":false,\"error\":{{\"message\":\"{e}\",\"line\":1,\"column\":1}}}}")
            .into_bytes()
    });
    RESULT.with(|r| {
        *r.borrow_mut() = json;
        r.borrow().len()
    })
}

#[no_mangle]
pub extern "C" fn korso_result() -> *const u8 {
    RESULT.with(|r| r.borrow().as_ptr())
}

#[derive(Serialize)]
#[serde(untagged)]
enum SpedeReply {
    Ok { ok: bool, run: SpedeRun },
    Failed { ok: bool, error: SpedeError },
}

#[no_mangle]
pub unsafe extern "C" fn korso_spede(source: *const u8, source_len: usize) -> usize {
    let source =
        String::from_utf8_lossy(std::slice::from_raw_parts(source, source_len)).into_owned();
    let reply = match run_spedescript(&source) {
        Ok(run) => SpedeReply::Ok { ok: true, run },
        Err(error) => SpedeReply::Failed { ok: false, error },
    };
    let json = serde_json::to_vec(&reply)
        .unwrap_or_else(|_| b"{\"ok\":false,\"error\":{\"message\":\"json\",\"line\":1}}".to_vec());
    RESULT.with(|r| {
        *r.borrow_mut() = json;
        r.borrow().len()
    })
}

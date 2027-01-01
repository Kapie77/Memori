// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Kapie77
//
// Memori - ponte JNI com o Android (arquivos via SAF, notificações, áudio,
// alarmes e ações vindas das notificações).

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicI32, Ordering};
use std::sync::{Mutex, OnceLock};

use android_activity::input::{ImeOptions, InputType, TextInputAction, TextInputState, TextSpan};
use android_activity::AndroidApp;
use jni::errors::ThrowRuntimeExAndDefault;
use jni::objects::{JClass, JString, JValue, JValueOwned};
use jni::strings::{JNIStr, JNIString};
use jni::sys::jint;
use jni::{jni_sig, jni_str, Env, EnvUnowned, JavaVM};

use crate::notify::NotifyAction;

static VM: OnceLock<JavaVM> = OnceLock::new();
static BRIDGE_CLASS: OnceLock<jni::refs::Global<jni::objects::JClass<'static>>> = OnceLock::new();
static IME_APP: Mutex<Option<AndroidApp>> = Mutex::new(None);
static IME_ACTION: AtomicI32 = AtomicI32::new(0);
static INSET_LEFT: AtomicI32 = AtomicI32::new(0);
static INSET_TOP: AtomicI32 = AtomicI32::new(0);
static INSET_RIGHT: AtomicI32 = AtomicI32::new(0);
static INSET_BOTTOM: AtomicI32 = AtomicI32::new(0);

/// Insets das barras do sistema/recorte, em pixels físicos.
pub fn safe_area_insets_px() -> (i32, i32, i32, i32) {
    (
        INSET_LEFT.load(Ordering::Acquire),
        INSET_TOP.load(Ordering::Acquire),
        INSET_RIGHT.load(Ordering::Acquire),
        INSET_BOTTOM.load(Ordering::Acquire),
    )
}

#[derive(Default)]
struct PendingState {
    actions: Vec<String>,
    file_results: HashMap<i32, String>,
}

fn pending() -> &'static Mutex<PendingState> {
    static STATE: OnceLock<Mutex<PendingState>> = OnceLock::new();
    STATE.get_or_init(|| Mutex::new(PendingState::default()))
}

/// Resultado de um seletor/salvador SAF.
#[derive(Debug, Clone)]
pub enum AndroidFileResult {
    Cancelled,
    Picked(PathBuf),
    Saved(String),
    Error(String),
}

fn remember_paths(data: String, cache: String) {
    if data.is_empty() {
        return;
    }
    let data = PathBuf::from(data);
    let cache = if cache.is_empty() {
        data.parent()
            .map(|parent| parent.join("cache"))
            .unwrap_or_else(|| data.join("cache"))
    } else {
        PathBuf::from(cache)
    };
    crate::storage::set_android_paths(data, cache);
}

fn with_env<F>(f: F)
where
    F: FnOnce(&mut Env<'_>) -> jni::errors::Result<()>,
{
    let Some(vm) = VM.get() else {
        return;
    };
    let _ = vm.attach_current_thread(|env| -> jni::errors::Result<()> { f(env) });
}

fn class_desc() -> &'static JNIStr {
    jni_str!("com/kapie77/memori/MemoriBridge")
}

/// Inicializa a ponte com a VM já em execução e publica os diretórios internos.
fn init_from_app(app: &AndroidApp) {
    let vm = unsafe { JavaVM::from_raw(app.vm_as_ptr().cast()) };
    let _ = VM.set(vm);
    if let Some(data) = app.internal_data_path() {
        let cache = data
            .parent()
            .map(|parent| parent.join("cache"))
            .unwrap_or_else(|| data.join("cache"));
        let _ = std::fs::create_dir_all(&data);
        let _ = std::fs::create_dir_all(&cache);
        crate::storage::set_android_paths(data, cache);
    }
}

/// Executa o aplicativo no Android usando o eframe (GameActivity + glow).
pub fn run(app: AndroidApp) {
    init_from_app(&app);
    *IME_APP.lock().unwrap_or_else(|err| err.into_inner()) = Some(app.clone());
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Memori")
            .with_app_id("com.memori.app"),
        android_app: Some(app),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "Memori",
        options,
        Box::new(|cc| Ok(Box::new(crate::RemindersApp::new(cc, false, None)))),
    );
}

fn call_static(
    method: &'static JNIStr,
    sig: &'static jni::signature::MethodSignature,
    args: &[JValue],
) {
    with_env(|env| {
        match BRIDGE_CLASS.get() {
            Some(class) => {
                let _ = env.call_static_method(class, method, sig, args);
            }
            None => {
                let _ = env.call_static_method(class_desc(), method, sig, args);
            }
        }
        Ok(())
    });
}

fn jstr<'local>(env: &mut Env<'local>, value: &str) -> Option<JString<'local>> {
    JString::from_str(env, value).ok()
}

/// Abre o seletor de arquivos do Android (Storage Access Framework).
pub fn pick_file(request: i32, mime: &str) {
    with_env(|env| {
        let Some(mime) = jstr(env, mime) else {
            return Ok(());
        };
        let _ = env.call_static_method(
            class_desc(),
            jni_str!("pickFile"),
            jni_sig!("(ILjava/lang/String;)V"),
            &[JValue::Int(request), JValue::Object(&mime)],
        );
        Ok(())
    });
}

/// Abre o salvador de arquivos do Android apontando para um arquivo temporário.
pub fn save_file(request: i32, name: &str, mime: &str, temp_path: &Path) {
    with_env(|env| {
        let Some(name) = jstr(env, name) else {
            return Ok(());
        };
        let Some(mime) = jstr(env, mime) else {
            return Ok(());
        };
        let Some(path) = jstr(env, &temp_path.to_string_lossy()) else {
            return Ok(());
        };
        let _ = env.call_static_method(
            class_desc(),
            jni_str!("saveFile"),
            jni_sig!("(ILjava/lang/String;Ljava/lang/String;Ljava/lang/String;)V"),
            &[
                JValue::Int(request),
                JValue::Object(&name),
                JValue::Object(&mime),
                JValue::Object(&path),
            ],
        );
        Ok(())
    });
}

/// Consulta (e consome) o resultado do seletor/salvador para `request`.
pub fn take_file_result(request: i32) -> Option<AndroidFileResult> {
    let raw = pending()
        .lock()
        .unwrap_or_else(|err| err.into_inner())
        .file_results
        .remove(&request)?;
    if raw.is_empty() {
        return Some(AndroidFileResult::Cancelled);
    }
    if let Some(name) = raw.strip_prefix("ok:") {
        return Some(AndroidFileResult::Saved(name.to_string()));
    }
    if let Some(err) = raw.strip_prefix("err:") {
        return Some(AndroidFileResult::Error(err.to_string()));
    }
    Some(AndroidFileResult::Picked(PathBuf::from(raw)))
}

/// Mostra uma notificação local. Quando `check_action` é verdadeiro, inclui a
/// ação "Conferido" para lembretes.
pub fn notify_reminder(
    id: &str,
    title: &str,
    body: &str,
    done_label: &str,
    open_label: &str,
    check_action: bool,
) {
    with_env(|env| {
        let Some(id) = jstr(env, id) else {
            return Ok(());
        };
        let Some(title) = jstr(env, title) else {
            return Ok(());
        };
        let Some(body) = jstr(env, body) else {
            return Ok(());
        };
        let Some(done) = jstr(env, done_label) else {
            return Ok(());
        };
        let Some(open) = jstr(env, open_label) else {
            return Ok(());
        };
        let _ = env.call_static_method(
            class_desc(),
            jni_str!("notifyReminder"),
            jni_sig!(
                "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Z)V"
            ),
            &[
                JValue::Object(&id),
                JValue::Object(&title),
                JValue::Object(&body),
                JValue::Object(&done),
                JValue::Object(&open),
                JValue::Bool(check_action),
            ],
        );
        Ok(())
    });
}

pub fn cancel_notification(id: &str) {
    with_env(|env| {
        let Some(id) = jstr(env, id) else {
            return Ok(());
        };
        let _ = env.call_static_method(
            class_desc(),
            jni_str!("cancelNotification"),
            jni_sig!("(Ljava/lang/String;)V"),
            &[JValue::Object(&id)],
        );
        Ok(())
    });
}

pub fn play_sound(path: &Path, volume: u32) {
    let volume = volume.min(100) as f32 / 100.0;
    with_env(|env| {
        let Some(path) = jstr(env, &path.to_string_lossy()) else {
            return Ok(());
        };
        let _ = env.call_static_method(
            class_desc(),
            jni_str!("playSound"),
            jni_sig!("(Ljava/lang/String;F)V"),
            &[JValue::Object(&path), JValue::Float(volume)],
        );
        Ok(())
    });
}

pub fn open_url(url: &str) {
    with_env(|env| {
        let Some(url) = jstr(env, url) else {
            return Ok(());
        };
        let _ = env.call_static_method(
            class_desc(),
            jni_str!("openUrl"),
            jni_sig!("(Ljava/lang/String;)V"),
            &[JValue::Object(&url)],
        );
        Ok(())
    });
}

/// Agenda o próximo alarme (0 cancela).
pub fn schedule_alarm(trigger_at_millis: i64) {
    with_env(|env| {
        let _ = env.call_static_method(
            class_desc(),
            jni_str!("scheduleAlarm"),
            jni_sig!("(J)V"),
            &[JValue::Long(trigger_at_millis)],
        );
        Ok(())
    });
}

pub fn is_app_foreground() -> bool {
    let Some(vm) = VM.get() else {
        return false;
    };
    vm.attach_current_thread(|env| -> jni::errors::Result<bool> {
        let result = match BRIDGE_CLASS.get() {
            Some(class) => {
                env.call_static_method(class, jni_str!("isAppForeground"), jni_sig!("()Z"), &[])?
            }
            None => env.call_static_method(
                class_desc(),
                jni_str!("isAppForeground"),
                jni_sig!("()Z"),
                &[],
            )?,
        };
        Ok(matches!(result, JValueOwned::Bool(true)))
    })
    .unwrap_or(false)
}

/// Ações (abrir/conferir) disparadas pelas notificações do Android.
pub fn take_action() -> Option<NotifyAction> {
    let mut state = pending().lock().unwrap_or_else(|err| err.into_inner());
    if state.actions.is_empty() {
        return None;
    }
    let raw = state.actions.remove(0);
    parse_action(&raw)
}

fn parse_action(raw: &str) -> Option<NotifyAction> {
    let trimmed = raw.trim();
    if trimmed.eq_ignore_ascii_case("open") {
        return Some(NotifyAction::Open);
    }
    trimmed
        .strip_prefix("check:")
        .and_then(|id| uuid::Uuid::parse_str(id.trim()).ok())
        .map(NotifyAction::Check)
}

// ---------------------------------------------------------------------------
// Entrada de texto (IME / teclado virtual)
// ---------------------------------------------------------------------------

/// Tipo de campo usado para configurar o teclado do Android.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AndroidImeField {
    Text,
    Password,
    Multiline,
    Number,
    Search,
}

/// Estado atual do editor de texto do GameActivity (offsets de seleção em
/// unidades UTF-16, como no `Editable` Java).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AndroidImeState {
    pub text: String,
    pub selection_start: usize,
    pub selection_end: usize,
    pub compose_start: i32,
    pub compose_end: i32,
}

pub fn ime_state() -> AndroidImeState {
    let app = IME_APP
        .lock()
        .unwrap_or_else(|err| err.into_inner())
        .clone();
    let Some(app) = app else {
        return AndroidImeState::default();
    };
    let state = app.text_input_state();
    AndroidImeState {
        text: state.text,
        selection_start: state.selection.start,
        selection_end: state.selection.end,
        compose_start: state
            .compose_region
            .map(|span| span.start as i32)
            .unwrap_or(-1),
        compose_end: state
            .compose_region
            .map(|span| span.end as i32)
            .unwrap_or(-1),
    }
}

pub fn ime_set_state(text: &str, selection_start: usize, selection_end: usize) {
    let app = IME_APP
        .lock()
        .unwrap_or_else(|err| err.into_inner())
        .clone();
    let Some(app) = app else {
        return;
    };
    app.set_text_input_state(TextInputState {
        text: text.to_string(),
        selection: TextSpan {
            start: selection_start,
            end: selection_end,
        },
        compose_region: None,
    });
}

pub fn ime_set_field(field: AndroidImeField) {
    let app = IME_APP
        .lock()
        .unwrap_or_else(|err| err.into_inner())
        .clone();
    let Some(app) = app else {
        return;
    };

    let (input_type, action) = match field {
        AndroidImeField::Text => (
            InputType::TYPE_CLASS_TEXT | InputType::TYPE_TEXT_FLAG_CAP_SENTENCES,
            TextInputAction::Done,
        ),
        AndroidImeField::Password => (
            InputType::TYPE_CLASS_TEXT
                | InputType::TYPE_TEXT_VARIATION_PASSWORD
                | InputType::TYPE_TEXT_FLAG_NO_SUGGESTIONS,
            TextInputAction::Done,
        ),
        AndroidImeField::Multiline => (
            InputType::TYPE_CLASS_TEXT
                | InputType::TYPE_TEXT_FLAG_MULTI_LINE
                | InputType::TYPE_TEXT_FLAG_CAP_SENTENCES,
            TextInputAction::None,
        ),
        AndroidImeField::Number => (InputType::TYPE_CLASS_NUMBER, TextInputAction::Done),
        AndroidImeField::Search => (
            InputType::TYPE_CLASS_TEXT | InputType::TYPE_TEXT_FLAG_NO_SUGGESTIONS,
            TextInputAction::Search,
        ),
    };
    let mut options = ImeOptions::IME_FLAG_NO_FULLSCREEN;
    options.set_action(action);
    app.set_ime_editor_info(input_type, action, options);
}

/// Ação do teclado (Done, Search etc.) enviada pelo Android via
/// `MemoriBridge.nativeOnImeAction`. Retorna e limpa a ação pendente.
pub fn take_ime_action() -> Option<i32> {
    let action = IME_ACTION.swap(0, Ordering::AcqRel);
    (action != 0).then_some(action)
}

// ---------------------------------------------------------------------------
// Métodos nativos chamados pelo Java (MemoriBridge)
// ---------------------------------------------------------------------------

#[no_mangle]
pub extern "system" fn Java_com_kapie77_memori_MemoriBridge_nativeSetPaths<'caller>(
    mut unowned_env: EnvUnowned<'caller>,
    _class: JClass<'caller>,
    data: JString<'caller>,
    cache: JString<'caller>,
) {
    let outcome = unowned_env.with_env(|env| -> jni::errors::Result<()> {
        if let Ok(vm) = env.get_java_vm() {
            let _ = VM.set(vm);
        }
        if BRIDGE_CLASS.get().is_none() {
            if let Ok(global) = env.new_global_ref(&_class) {
                let _ = BRIDGE_CLASS.set(global);
            }
        }
        let data = data.try_to_string(env).unwrap_or_default();
        let cache = cache.try_to_string(env).unwrap_or_default();
        remember_paths(data, cache);
        Ok(())
    });
    outcome.resolve::<ThrowRuntimeExAndDefault>();
}

#[no_mangle]
pub extern "system" fn Java_com_kapie77_memori_MemoriBridge_nativeOnFileResult<'caller>(
    mut unowned_env: EnvUnowned<'caller>,
    _class: JClass<'caller>,
    request: jint,
    result: JString<'caller>,
) {
    let outcome = unowned_env.with_env(|env| -> jni::errors::Result<()> {
        let text = result.try_to_string(env).unwrap_or_default();
        pending()
            .lock()
            .unwrap_or_else(|err| err.into_inner())
            .file_results
            .insert(request, text);
        Ok(())
    });
    outcome.resolve::<ThrowRuntimeExAndDefault>();
}

#[no_mangle]
pub extern "system" fn Java_com_kapie77_memori_MemoriBridge_nativeOnAction<'caller>(
    mut unowned_env: EnvUnowned<'caller>,
    _class: JClass<'caller>,
    action: JString<'caller>,
) {
    let outcome = unowned_env.with_env(|env| -> jni::errors::Result<()> {
        if let Ok(vm) = env.get_java_vm() {
            let _ = VM.set(vm);
        }
        let text = action.try_to_string(env).unwrap_or_default();
        if !text.trim().is_empty() {
            pending()
                .lock()
                .unwrap_or_else(|err| err.into_inner())
                .actions
                .push(text);
        }
        Ok(())
    });
    outcome.resolve::<ThrowRuntimeExAndDefault>();
}

#[no_mangle]
pub extern "system" fn Java_com_kapie77_memori_MemoriBridge_nativeOnImeAction<'caller>(
    _unowned_env: EnvUnowned<'caller>,
    _class: JClass<'caller>,
    action: jint,
) {
    IME_ACTION.store(action, Ordering::Release);
}

#[no_mangle]
pub extern "system" fn Java_com_kapie77_memori_MemoriBridge_nativeOnInsets<'caller>(
    _unowned_env: EnvUnowned<'caller>,
    _class: JClass<'caller>,
    left: jint,
    top: jint,
    right: jint,
    bottom: jint,
) {
    INSET_LEFT.store(left.max(0), Ordering::Release);
    INSET_TOP.store(top.max(0), Ordering::Release);
    INSET_RIGHT.store(right.max(0), Ordering::Release);
    INSET_BOTTOM.store(bottom.max(0), Ordering::Release);
}

#[no_mangle]
pub extern "system" fn Java_com_kapie77_memori_MemoriBridge_nativeOnAlarm<'caller>(
    mut unowned_env: EnvUnowned<'caller>,
    _class: JClass<'caller>,
) {
    let outcome = unowned_env.with_env(|env| -> jni::errors::Result<()> {
        if let Ok(vm) = env.get_java_vm() {
            let _ = VM.set(vm);
        }
        Ok(())
    });
    outcome.resolve::<ThrowRuntimeExAndDefault>();
    if VM.get().is_none() {
        return;
    }
    crate::background::on_alarm();
}

// Silence unused import warnings on helper-only conversions.
#[allow(dead_code)]
fn _unused(_: JNIString) {}

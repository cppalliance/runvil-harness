//! The Packs a Plugin's entry point inserts: making one run's instance of
//! a Pack, the functions an RV_PACK_NEW's `RvPackNewArgs` and an
//! RV_PACK_RENDER's `RvPackRenderArgs` carry, and the senders of
//! RV_PACK_NEW, RV_PACK_RENDER, and RV_PACK_DELETE.

use std::collections::HashMap;
use std::ffi::c_void;
use std::mem;
use std::ptr;
use std::sync::Arc;

use runvil_plugin::{
    BoxFuture, Error, ErrorCode, ModelInfo, Pack, PackId, RenderContext, ThinkingMode, ToolContext,
    ToolId, ToolInfo, ToolOutput, make_tool_error,
};
use runvil_plugin_sys::{
    RV_ERR_UNSUPPORTED, RV_MAX_NAME, RV_MAX_TOOL_TEXT, RV_OK, RV_PACK_DELETE, RV_PACK_NEW,
    RV_PACK_RENDER, RV_TOOL_CHANGES_FILES, RvCall, RvPackNewArgs, RvPackRenderArgs, RvStatus,
    RvToolInfo, RvVerb,
};
use serde_json::{Value, json};

use crate::call::Steps;
use crate::plugin::{Plugin, is_segment, new_call};
use crate::session::{self, AddedTool, Field, Shape, answer, field, rv_str, shape, size_field};

#[cfg(test)]
#[path = "pack-tests.rs"]
mod tests;

const TOOL_INFO: Shape = shape!("add_tool", "info", "RvToolInfo");
const TOOL_NAME: Field = field!("the tool's name", 64, RV_MAX_NAME);
const WIRE_NAME: Field = field!("the tool's wire name", 64, RV_MAX_NAME);
const DESCRIPTION: Field = field!("the tool's description", 65536, RV_MAX_TOOL_TEXT);
const PARAMETERS: Field = field!("the tool's parameter schema", 65536, RV_MAX_TOOL_TEXT);

/// Sends RV_PACK_NEW for `pack` on `plugin` and makes the run's instance
/// from the tools the Plugin added.
///
/// # Errors
/// Returns the Plugin's refusal with its reason as the message, or a
/// failure that names how the Plugin broke the contract or the status
/// RV_PACK_NEW returned.
pub(crate) fn new_pack(
    plugin: &Arc<Plugin>,
    pack_name: &str,
    id: &PackId,
) -> Result<Arc<dyn Pack>, Error> {
    let (instance, added) = send_pack_new(plugin, pack_name)?;
    // The instance owns `instance` from here, so a tool that cannot be
    // named below still gets its RV_PACK_DELETE.
    let mut pack = EntryPack {
        plugin: Arc::clone(plugin),
        id: id.clone(),
        instance,
        tools: Vec::new(),
        raw_parameters: HashMap::new(),
    };
    for mut tool in added {
        let raw_parameters = tool.raw_parameters.take();
        let (tool_id, info) = tool_info(id, tool)?;
        if let Some(raw) = raw_parameters {
            pack.raw_parameters.insert(tool_id, raw);
        }
        pack.tools.push(info);
    }
    Ok(Arc::new(pack))
}

/// The catalog entry of the tool `added` under the Pack id `id`. The
/// entry says that the tool changes files when the tool's flags did.
fn tool_info(id: &PackId, added: AddedTool) -> Result<(ToolId, ToolInfo), Error> {
    let tool_id = ToolId::parse(&format!("{id}/{}", added.name)).map_err(|error| {
        make_tool_error(
            ErrorCode::ToolOther,
            format!(
                "the tool {} of the Pack {id} could not be named",
                added.name
            ),
        )
        .with_cause(&error)
    })?;
    let info = ToolInfo::new(added.name, added.description, added.parameters)
        .with_pack(id.to_string())
        .with_changes_files(added.changes_files);
    let info = match added.wire_name {
        Some(wire_name) => info.with_wire_name(wire_name),
        None => info,
    };
    Ok((tool_id, info))
}

/// One run's instance of a Pack that a Plugin's entry point made. It
/// holds an `Arc` of the Plugin, so the Plugin outlives it, and dropping
/// it sends RV_PACK_DELETE once.
pub(crate) struct EntryPack {
    pub(crate) plugin: Arc<Plugin>,
    /// The Pack's id, which the ids of its tools start with.
    id: PackId,
    /// The pointer RV_PACK_NEW set, which each of the instance's calls
    /// passes back and the loader never reads through.
    instance: *mut c_void,
    tools: Vec<ToolInfo>,
    /// Preserved schema text for catalog tools whose re-serialized JSON
    /// grows past `RV_MAX_TOOL_TEXT`.
    raw_parameters: HashMap<ToolId, String>,
}

impl EntryPack {
    /// An `RvCall` that sends `verb` to this instance.
    pub(crate) fn new_call(&self, verb: u32) -> RvCall {
        RvCall {
            pack_run: self.instance,
            ..new_call(verb, self.plugin.instance.plugin)
        }
    }

    /// Sends `call` through the Plugin's entry point.
    ///
    /// # Safety
    /// `call` must follow the C contract for its verb, with this
    /// instance's pointers, and its `args` must stay valid for the call.
    pub(crate) unsafe fn send(&self, call: &mut RvCall) -> RvStatus {
        // SAFETY: inserting the Plugin required its entry point to follow
        // the contract and not unwind, and the caller vouches for `call`.
        unsafe { (self.plugin.instance.entry)(call) }
    }
}

impl Drop for EntryPack {
    fn drop(&mut self) {
        let mut call = self.new_call(RV_PACK_DELETE);
        // SAFETY: `instance` is the pointer a successful RV_PACK_NEW set,
        // and this drop is its only delete. Each tool call of the instance
        // borrows it, so every one of them has ended.
        let _status = session::closed(|| unsafe { self.send(&mut call) });
    }
}

// SAFETY: the `# Threads and lifetime` section of `runvil-plugin-sys` lets
// RV_PACK_DELETE, each render, and each tool call come on any thread, and
// the loader never reads through `instance`.
unsafe impl Send for EntryPack {}
// SAFETY: the same section lets tool calls and renders of one Pack instance
// run at the same time, and `&self` only hands out the pointer those calls
// pass back.
unsafe impl Sync for EntryPack {}

impl Pack for EntryPack {
    fn tools(&self) -> Vec<ToolInfo> {
        self.tools.clone()
    }

    fn call<'a>(
        &'a self,
        cx: ToolContext<'a>,
        args: Value,
    ) -> BoxFuture<'a, Result<ToolOutput, Error>> {
        Box::pin(Steps::new(self, &cx, &args))
    }

    /// Sends RV_PACK_RENDER with the offered tools and the model as JSON
    /// text, and returns the tools the Plugin lists. The verb comes and
    /// goes in one call, so the future is ready at once.
    fn render<'a>(
        &'a self,
        cx: RenderContext<'a>,
        offered: Vec<ToolInfo>,
    ) -> BoxFuture<'a, Result<Vec<ToolInfo>, Error>> {
        Box::pin(std::future::ready(self.send_render(&cx, offered)))
    }
}

/// The JSON text of an object that describes `model`, as the contract
/// lends it to a render and a tool call: `context` when the model
/// reports one, `description`, `name`, `provider` when the catalog names
/// one, `server`, and `thinking`, with the keys sorted. A model of a
/// mode this loader does not know reads `never`, the claim that asks
/// least of the model.
pub(crate) fn model_text(model: &ModelInfo) -> String {
    let thinking = match model.thinking() {
        Some(ThinkingMode::Always) => "always",
        Some(ThinkingMode::Switchable) => "switchable",
        _ => "never",
    };
    let mut object = serde_json::Map::new();
    if let Some(context) = model.context() {
        object.insert("context".to_owned(), json!(context.get()));
    }
    object.insert("description".to_owned(), json!(model.description()));
    object.insert("name".to_owned(), json!(model.id().name()));
    if let Some(provider) = model.provider() {
        object.insert("provider".to_owned(), json!(provider));
    }
    object.insert("server".to_owned(), json!(model.id().server()));
    object.insert("thinking".to_owned(), json!(thinking));
    Value::Object(object).to_string()
}

impl EntryPack {
    /// Sends RV_PACK_RENDER and reads what the Plugin lists. A Plugin that
    /// answers RV_ERR_UNSUPPORTED does not render, so the model is shown
    /// the offered tools as they are. A refusal, a misuse, and any other
    /// status fail the render with a message that says which.
    fn send_render(
        &self,
        cx: &RenderContext<'_>,
        offered: Vec<ToolInfo>,
    ) -> Result<Vec<ToolInfo>, Error> {
        let model = model_text(cx.model);
        let schemas: Vec<String> = offered
            .iter()
            .map(|tool| {
                let compact = tool.input_schema.to_string();
                if compact.len() > RV_MAX_TOOL_TEXT {
                    ToolId::from_tool_info(tool)
                        .ok()
                        .and_then(|id| self.raw_parameters.get(&id))
                        .filter(|raw| {
                            serde_json::from_str::<Value>(raw).ok().as_ref()
                                == Some(&tool.input_schema)
                        })
                        .cloned()
                        .unwrap_or(compact)
                } else {
                    compact
                }
            })
            .collect();
        let infos: Vec<RvToolInfo> = offered
            .iter()
            .zip(&schemas)
            .map(|(tool, parameters)| RvToolInfo {
                size: size_field::<RvToolInfo>(),
                flags: if tool.changes_files {
                    RV_TOOL_CHANGES_FILES
                } else {
                    0
                },
                name: rv_str(&tool.name),
                wire_name: rv_str(tool.wire_name.as_deref().unwrap_or("")),
                description: rv_str(&tool.description),
                parameters: rv_str(parameters),
            })
            .collect();
        let mut call = self.new_call(RV_PACK_RENDER);
        let (status, mut session) = session::open(RV_PACK_RENDER, |ctx| {
            let args = RvPackRenderArgs {
                size: size_field::<RvPackRenderArgs>(),
                reserved: 0,
                ctx,
                entry: rv_str(cx.entry),
                model: rv_str(&model),
                offered: if infos.is_empty() {
                    ptr::null()
                } else {
                    infos.as_ptr()
                },
                offered_len: infos.len(),
                refuse: session::refuse::<RV_PACK_RENDER>,
                add_tool: add_tool::<RV_PACK_RENDER>,
            };
            call.args = (&raw const args).cast();
            // SAFETY: inserting the Plugin required its entry point to
            // follow the contract and not unwind, `call` is a live
            // `RvCall` of this instance that nothing else uses, and its
            // `args` and everything they point at are live for the call.
            unsafe { self.send(&mut call) }
        });
        let failed = |message: String| make_tool_error(ErrorCode::ToolOther, message);
        if let Some(reason) = session.refusal.take() {
            return Err(failed(format!(
                "the Plugin {} declined to render the Pack {}: {reason}",
                self.plugin.name(),
                self.id
            )));
        }
        if let Some(misuse) = session.misuse.take() {
            return Err(failed(format!(
                "the Plugin {} misused the render functions for the Pack {}: {misuse}",
                self.plugin.name(),
                self.id
            )));
        }
        match status {
            RV_OK => {}
            RV_ERR_UNSUPPORTED => return Ok(offered),
            other => {
                return Err(failed(format!(
                    "the Plugin {} answered RV_PACK_RENDER for the Pack {} with status {other}",
                    self.plugin.name(),
                    self.id
                )));
            }
        }
        mem::take(&mut session.tools)
            .into_iter()
            .map(|tool| tool_info(&self.id, tool).map(|(_, info)| info))
            .collect()
    }
}

/// Records one tool that the open call of `VERB` (`RV_PACK_NEW` or
/// `RV_PACK_RENDER`) is given, validated. Returns RV_OK or RV_ERR_MISUSE.
///
/// # Safety
/// `info` must be NULL, or point at a readable `RvToolInfo` whose strings
/// are valid for their lengths, for the duration of the call.
pub(crate) unsafe extern "C" fn add_tool<const VERB: RvVerb>(
    ctx: *mut c_void,
    info: *const RvToolInfo,
) -> RvStatus {
    let twice = if VERB == RV_PACK_NEW {
        "two tools of one Pack instance share a name"
    } else {
        "two tools of one render share a name"
    };
    answer(ctx, VERB, |session| {
        // SAFETY: the caller makes `info` readable if it is not NULL.
        let info = unsafe { TOOL_INFO.read(info) }?;
        if info.flags & !RV_TOOL_CHANGES_FILES != 0 {
            return Err("the tool's flags set a bit that is not one of the RV_TOOL constants");
        }
        // SAFETY: the contract makes each string valid for its length.
        let name = unsafe { TOOL_NAME.read(info.name) }?;
        if !is_segment(&name) {
            return Err("the tool's name is not one name segment, such as `fetch`");
        }
        if session.tools.iter().any(|tool| tool.name == name) {
            return Err(twice);
        }
        // SAFETY: as above.
        let wire_name = unsafe { WIRE_NAME.read(info.wire_name) }?;
        if !wire_name.is_empty() && !is_wire_name(&wire_name) {
            return Err(
                "the tool's wire name must start with an ASCII letter and hold only ASCII letters, digits, `_`, and `-`",
            );
        }
        // SAFETY: as above.
        let description = unsafe { DESCRIPTION.read(info.description) }?;
        if description.is_empty() {
            return Err("the tool's description is empty");
        }
        // SAFETY: as above.
        let raw = unsafe { PARAMETERS.read(info.parameters) }?;
        let parameters = serde_json::from_str::<Value>(&raw)
            .ok()
            .filter(Value::is_object)
            .ok_or("the tool's parameter schema is not the JSON text of an object")?;
        let raw_parameters = (parameters.to_string().len() > RV_MAX_TOOL_TEXT).then_some(raw);
        session.tools.push(AddedTool {
            name,
            wire_name: (!wire_name.is_empty()).then_some(wire_name),
            description,
            parameters,
            raw_parameters,
            changes_files: info.flags & RV_TOOL_CHANGES_FILES != 0,
        });
        Ok(RV_OK)
    })
}

/// Whether `name` starts with an ASCII letter followed by ASCII letters,
/// digits, `_`, and `-`, matching Engine `ToolSchema` wire names.
fn is_wire_name(name: &str) -> bool {
    let bytes = name.as_bytes();
    bytes.first().is_some_and(u8::is_ascii_alphabetic)
        && bytes[1..]
            .iter()
            .all(|byte| byte.is_ascii_alphanumeric() || *byte == b'_' || *byte == b'-')
}

/// Sends RV_PACK_NEW for the Pack `plugin` inserted under the name `pack`,
/// and returns the instance pointer the Plugin set and the tools it
/// added. A call this rejects gets no RV_PACK_DELETE.
///
/// The message of each failure is the reason the run goes without the
/// Pack: the Plugin's own reason for a refusal, how the Plugin broke the
/// contract, or the status it returned.
fn send_pack_new(plugin: &Plugin, pack: &str) -> Result<(*mut c_void, Vec<AddedTool>), Error> {
    let mut call = new_call(RV_PACK_NEW, plugin.instance.plugin);
    let (status, mut session) = session::open(RV_PACK_NEW, |ctx| {
        let args = RvPackNewArgs {
            size: size_field::<RvPackNewArgs>(),
            reserved: 0,
            ctx,
            pack: rv_str(pack),
            refuse: session::refuse::<RV_PACK_NEW>,
            add_tool: add_tool::<RV_PACK_NEW>,
        };
        call.args = (&raw const args).cast();
        // SAFETY: inserting the Plugin required its entry point to follow
        // the contract and not unwind, `call` is a live `RvCall` that
        // nothing else uses, and its `args` is live for the call.
        unsafe { (plugin.instance.entry)(&raw mut call) }
    });
    let unavailable = |message: String| make_tool_error(ErrorCode::ToolOther, message);
    if let Some(reason) = session.refusal.take() {
        return Err(unavailable(reason));
    }
    if let Some(misuse) = session.misuse.take() {
        return Err(unavailable(format!(
            "the Plugin {} misused the Pack functions: {misuse}",
            plugin.name()
        )));
    }
    if status != RV_OK {
        return Err(unavailable(format!(
            "the Plugin {} answered RV_PACK_NEW with status {status}",
            plugin.name()
        )));
    }
    Ok((call.pack_run, mem::take(&mut session.tools)))
}

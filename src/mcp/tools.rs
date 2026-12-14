//! MCP tool registry.
//!
//! Each `ToolSpec` describes one MCP tool and knows how to translate MCP
//! arguments (free-form JSON) into the argv vector we pass to a child
//! `hubspot` process. Keeping the surface data-driven avoids re-implementing
//! the CLI's command handlers.

use serde_json::{json, Value};

/// Protocol version we advertise during `initialize`.
pub const MCP_PROTOCOL_VERSION: &str = "2024-11-05";

/// A single MCP tool.
pub struct ToolSpec {
    pub name: &'static str,
    pub description: &'static str,
    /// JSON Schema for the tool's arguments.
    pub input_schema: fn() -> Value,
    /// Build the argv to pass to a child `hubspot` process.
    pub build_argv: fn(&Value) -> Result<Vec<String>, String>,
}

/// Full tool catalog. Order is preserved in `tools/list` responses.
/// Built once; later calls return the cached list.
pub fn all_tools() -> &'static [ToolSpec] {
    static TOOLS: std::sync::OnceLock<Vec<ToolSpec>> = std::sync::OnceLock::new();
    TOOLS.get_or_init(build_tools)
}

fn build_tools() -> Vec<ToolSpec> {
    let mut v = Vec::new();
    v.extend(auth_tools());
    v.extend(discover_tools());
    for obj in OBJECTS {
        v.extend(crud_tools_for(obj));
    }
    v.extend(custom_object_extras());
    v.extend(association_tools());
    v.extend(property_tools());
    v.extend(pipeline_tools());
    v.extend(owner_tools());
    v
}

/// Look up a tool by name.
pub fn find_tool(name: &str) -> Option<&'static ToolSpec> {
    all_tools().iter().find(|t| t.name == name)
}

/// CRM object descriptor. `(cli_slug, tool_slug, display)`.
struct ObjectDesc {
    /// How the CLI spells it (`contacts`, `line-items`, ...).
    cli: &'static str,
    /// How the tool name spells it (`contacts`, `line_items`, ...).
    tool: &'static str,
    /// Human-readable singular description (for tool summaries).
    noun: &'static str,
    /// The CLI has `search` for this object.
    search: bool,
    /// The CLI has batch-create/batch-update/batch-read.
    batch: bool,
    /// The CLI has `merge`.
    merge: bool,
    /// `create` accepts `--associate`.
    associate: bool,
}

const OBJECTS: &[ObjectDesc] = &[
    ObjectDesc {
        cli: "contacts",
        tool: "contacts",
        noun: "contact",
        search: true,
        batch: true,
        merge: true,
        associate: true,
    },
    ObjectDesc {
        cli: "companies",
        tool: "companies",
        noun: "company",
        search: true,
        batch: true,
        merge: true,
        associate: true,
    },
    ObjectDesc {
        cli: "deals",
        tool: "deals",
        noun: "deal",
        search: true,
        batch: true,
        merge: true,
        associate: true,
    },
    ObjectDesc {
        cli: "tickets",
        tool: "tickets",
        noun: "ticket",
        search: true,
        batch: true,
        merge: false,
        associate: true,
    },
    ObjectDesc {
        cli: "products",
        tool: "products",
        noun: "product",
        search: true,
        batch: true,
        merge: false,
        associate: false,
    },
    ObjectDesc {
        cli: "quotes",
        tool: "quotes",
        noun: "quote",
        search: false,
        batch: false,
        merge: false,
        associate: true,
    },
    ObjectDesc {
        cli: "line-items",
        tool: "line_items",
        noun: "line item",
        search: false,
        batch: true,
        merge: false,
        associate: true,
    },
];

/// Build the eight CRUD + search tools for a standard CRM object type.
fn crud_tools_for(obj: &'static ObjectDesc) -> Vec<ToolSpec> {
    let mut v = vec![
        ToolSpec {
            name: leak(format!("crm_{}_list", obj.tool)),
            description: leak(format!(
                "List {} records with pagination. Returns the `{{success,data,paging}}` envelope.",
                obj.noun
            )),
            input_schema: list_schema,
            build_argv: list_argv_for(obj.cli),
        },
        ToolSpec {
            name: leak(format!("crm_{}_get", obj.tool)),
            description: leak(format!("Get a single {} by ID.", obj.noun)),
            input_schema: get_schema,
            build_argv: get_argv_for(obj.cli),
        },
        ToolSpec {
            name: leak(format!("crm_{}_create", obj.tool)),
            description: leak(format!(
                "Create a new {}. Pass `properties` as a JSON object.",
                obj.noun
            )),
            input_schema: if obj.associate {
                create_schema
            } else {
                create_schema_no_associate
            },
            build_argv: create_argv_for(obj.cli),
        },
        ToolSpec {
            name: leak(format!("crm_{}_update", obj.tool)),
            description: leak(format!(
                "Update an existing {}. Pass `id` and `properties` (JSON object).",
                obj.noun
            )),
            input_schema: update_schema,
            build_argv: update_argv_for(obj.cli),
        },
        ToolSpec {
            name: leak(format!("crm_{}_delete", obj.tool)),
            description: leak(format!("Archive (soft-delete) a {} by ID.", obj.noun)),
            input_schema: delete_schema,
            build_argv: delete_argv_for(obj.cli),
        },
    ];
    if obj.search {
        v.push(ToolSpec {
            name: leak(format!("crm_{}_search", obj.tool)),
            description: leak(format!(
                "Search {}s. Use `query` for simple searches or `filter_groups` (JSON) for complex filters.",
                obj.noun
            )),
            input_schema: search_schema,
            build_argv: search_argv_for(obj.cli),
        });
    }
    if obj.batch {
        v.push(ToolSpec {
            name: leak(format!("crm_{}_batch_create", obj.tool)),
            description: leak(format!(
                "Create many {}s. `inputs` is an array of {{\"properties\": {{...}}}}; any size, sent in chunks of 100. Returns a per-chunk report; partial failures set isError.",
                obj.noun
            )),
            input_schema: batch_write_schema,
            build_argv: batch_create_argv_for(obj.cli),
        });
        v.push(ToolSpec {
            name: leak(format!("crm_{}_batch_update", obj.tool)),
            description: leak(format!(
                "Update many {}s. `inputs` is an array of {{\"id\": ..., \"properties\": {{...}}}}; sent in chunks of 100.",
                obj.noun
            )),
            input_schema: batch_write_schema,
            build_argv: batch_update_argv_for(obj.cli),
        });
        v.push(ToolSpec {
            name: leak(format!("crm_{}_batch_read", obj.tool)),
            description: leak(format!(
                "Read many {}s by ID (any number; requested in chunks of 100).",
                obj.noun
            )),
            input_schema: batch_read_schema,
            build_argv: batch_read_argv_for(obj.cli),
        });
    }
    if obj.merge {
        v.push(ToolSpec {
            name: leak(format!("crm_{}_merge", obj.tool)),
            description: leak(format!(
                "Merge the {} `secondary` into `primary` (irreversible).",
                obj.noun
            )),
            input_schema: merge_schema,
            build_argv: merge_argv_for(obj.cli),
        });
    }
    v
}

// ---- Schemas (returned as `fn()` pointers, so closures aren't allowed). ----

fn list_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "limit": {"type": "integer", "minimum": 1, "default": 10, "description": "Maximum results; above 100 fetches several pages"},
            "after": {"type": "string", "description": "Pagination cursor from previous response"},
            "properties": {"type": "array", "items": {"type": "string"}, "description": "Extra property names to include"},
            "archived": {"type": "boolean", "default": false},
            "all": {"type": "boolean", "default": false, "description": "Follow cursors and return every record"}
        },
        "additionalProperties": false
    })
}

fn get_schema() -> Value {
    json!({
        "type": "object",
        "required": ["id"],
        "properties": {
            "id": {"type": "string", "description": "HubSpot object ID"},
            "properties": {"type": "array", "items": {"type": "string"}}
        },
        "additionalProperties": false
    })
}

fn create_schema() -> Value {
    json!({
        "type": "object",
        "required": ["properties"],
        "properties": {
            "properties": {"type": "object", "description": "Property name-value map"},
            "associate": {"type": "array", "items": {"type": "string"}, "description": "`type:id` pairs"},
            "dry_run": {"type": "boolean", "default": false, "description": "Return the request(s) that would be sent without sending them"}
        },
        "additionalProperties": false
    })
}

fn create_schema_no_associate() -> Value {
    json!({
        "type": "object",
        "required": ["properties"],
        "properties": {
            "properties": {"type": "object", "description": "Property name-value map"},
            "dry_run": {"type": "boolean", "default": false, "description": "Return the request(s) that would be sent without sending them"}
        },
        "additionalProperties": false
    })
}

fn batch_write_schema() -> Value {
    json!({
        "type": "object",
        "required": ["inputs"],
        "properties": {
            "inputs": {"type": "array", "items": {"type": "object"}, "description": "Batch inputs"},
            "dry_run": {"type": "boolean", "default": false, "description": "Return the request(s) that would be sent without sending them"}
        },
        "additionalProperties": false
    })
}

fn batch_read_schema() -> Value {
    json!({
        "type": "object",
        "required": ["ids"],
        "properties": {
            "ids": {"type": "array", "items": {"type": "string"}},
            "properties": {"type": "array", "items": {"type": "string"}}
        },
        "additionalProperties": false
    })
}

fn merge_schema() -> Value {
    json!({
        "type": "object",
        "required": ["primary", "secondary"],
        "properties": {
            "primary": {"type": "string", "description": "ID of the record to keep"},
            "secondary": {"type": "string", "description": "ID of the record merged into primary"},
            "dry_run": {"type": "boolean", "default": false, "description": "Return the request(s) that would be sent without sending them"}
        },
        "additionalProperties": false
    })
}

fn update_schema() -> Value {
    json!({
        "type": "object",
        "required": ["id", "properties"],
        "properties": {
            "id": {"type": "string"},
            "properties": {"type": "object"},
            "dry_run": {"type": "boolean", "default": false, "description": "Return the request(s) that would be sent without sending them"}
        },
        "additionalProperties": false
    })
}

fn delete_schema() -> Value {
    json!({
        "type": "object",
        "required": ["id"],
        "properties": {
            "id": {"type": "string"},
            "dry_run": {"type": "boolean", "default": false, "description": "Return the request(s) that would be sent without sending them"}
        },
        "additionalProperties": false
    })
}

fn search_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "query": {"type": "string"},
            "filter_groups": {"type": "array", "description": "HubSpot filter-groups JSON"},
            "properties": {"type": "array", "items": {"type": "string"}},
            "limit": {"type": "integer", "minimum": 1, "default": 10},
            "after": {"type": "string"},
            "all": {"type": "boolean", "default": false, "description": "Follow cursors (HubSpot caps search at 10,000 results)"}
        },
        "additionalProperties": false
    })
}

// ---- argv builders (returned as `fn` pointers, captured via const tables). ----
//
// We materialise one fn per (object, op) pair via a small trampoline macro-
// style: `list_argv_for(cli)` returns the right `fn(&Value) -> ...` pointer.

macro_rules! dispatch_by_cli {
    ($cli:expr, $fn:ident) => {
        match $cli {
            "contacts" => $fn::<0>,
            "companies" => $fn::<1>,
            "deals" => $fn::<2>,
            "tickets" => $fn::<3>,
            "products" => $fn::<4>,
            "quotes" => $fn::<5>,
            "line-items" => $fn::<6>,
            _ => unreachable!(
                "unknown cli object '{}' — OBJECTS and CLI_SLUGS are kept in sync by tests",
                $cli
            ),
        }
    };
}

const CLI_SLUGS: [&str; 7] = [
    "contacts",
    "companies",
    "deals",
    "tickets",
    "products",
    "quotes",
    "line-items",
];

fn list_argv_for(cli: &'static str) -> fn(&Value) -> Result<Vec<String>, String> {
    dispatch_by_cli!(cli, list_argv_impl)
}

fn list_argv_impl<const I: usize>(args: &Value) -> Result<Vec<String>, String> {
    let mut argv = vec!["crm".into(), CLI_SLUGS[I].into(), "list".into()];
    append_list_args(args, &mut argv);
    Ok(argv)
}

fn get_argv_for(cli: &'static str) -> fn(&Value) -> Result<Vec<String>, String> {
    dispatch_by_cli!(cli, get_argv_impl)
}

fn get_argv_impl<const I: usize>(args: &Value) -> Result<Vec<String>, String> {
    let id = require_str(args, "id")?;
    let mut argv = vec!["crm".into(), CLI_SLUGS[I].into(), "get".into(), id];
    if let Some(props) = args.get("properties").and_then(|v| v.as_array()) {
        if !props.is_empty() {
            argv.push("--properties".into());
            argv.push(join_csv(props));
        }
    }
    Ok(argv)
}

fn create_argv_for(cli: &'static str) -> fn(&Value) -> Result<Vec<String>, String> {
    dispatch_by_cli!(cli, create_argv_impl)
}

fn create_argv_impl<const I: usize>(args: &Value) -> Result<Vec<String>, String> {
    let props = require_obj(args, "properties")?;
    let mut argv = vec![
        "crm".into(),
        CLI_SLUGS[I].into(),
        "create".into(),
        "--properties".into(),
        serde_json::to_string(&props).map_err(|e| e.to_string())?,
    ];
    if let Some(assoc) = args
        .get("associate")
        .and_then(|v| v.as_array())
        .filter(|_| OBJECTS[I].associate)
    {
        for a in assoc {
            if let Some(s) = a.as_str() {
                argv.push("--associate".into());
                argv.push(s.to_string());
            }
        }
    }
    Ok(argv)
}

fn update_argv_for(cli: &'static str) -> fn(&Value) -> Result<Vec<String>, String> {
    dispatch_by_cli!(cli, update_argv_impl)
}

fn update_argv_impl<const I: usize>(args: &Value) -> Result<Vec<String>, String> {
    let id = require_str(args, "id")?;
    let props = require_obj(args, "properties")?;
    Ok(vec![
        "crm".into(),
        CLI_SLUGS[I].into(),
        "update".into(),
        id,
        "--properties".into(),
        serde_json::to_string(&props).map_err(|e| e.to_string())?,
    ])
}

fn delete_argv_for(cli: &'static str) -> fn(&Value) -> Result<Vec<String>, String> {
    dispatch_by_cli!(cli, delete_argv_impl)
}

fn delete_argv_impl<const I: usize>(args: &Value) -> Result<Vec<String>, String> {
    let id = require_str(args, "id")?;
    Ok(vec![
        "crm".into(),
        CLI_SLUGS[I].into(),
        "delete".into(),
        id,
        "--yes".into(),
    ])
}

fn search_argv_for(cli: &'static str) -> fn(&Value) -> Result<Vec<String>, String> {
    dispatch_by_cli!(cli, search_argv_impl)
}

fn search_argv_impl<const I: usize>(args: &Value) -> Result<Vec<String>, String> {
    let mut argv = vec!["crm".into(), CLI_SLUGS[I].into(), "search".into()];
    if let Some(q) = args.get("query").and_then(|v| v.as_str()) {
        argv.push("--query".into());
        argv.push(q.into());
    }
    if let Some(fg) = args.get("filter_groups") {
        argv.push("--filter-groups".into());
        argv.push(serde_json::to_string(fg).map_err(|e| e.to_string())?);
    }
    if let Some(props) = args.get("properties").and_then(|v| v.as_array()) {
        if !props.is_empty() {
            argv.push("--properties".into());
            argv.push(join_csv(props));
        }
    }
    if let Some(l) = args.get("limit").and_then(|v| v.as_u64()) {
        argv.push("--limit".into());
        argv.push(l.to_string());
    }
    if let Some(a) = args.get("after").and_then(|v| v.as_str()) {
        argv.push("--after".into());
        argv.push(a.into());
    }
    if flag(args, "all") {
        argv.push("--all".into());
    }
    Ok(argv)
}

fn batch_create_argv_for(cli: &'static str) -> fn(&Value) -> Result<Vec<String>, String> {
    dispatch_by_cli!(cli, batch_create_argv_impl)
}

fn batch_create_argv_impl<const I: usize>(args: &Value) -> Result<Vec<String>, String> {
    batch_write_argv(CLI_SLUGS[I], "batch-create", args)
}

fn batch_update_argv_for(cli: &'static str) -> fn(&Value) -> Result<Vec<String>, String> {
    dispatch_by_cli!(cli, batch_update_argv_impl)
}

fn batch_update_argv_impl<const I: usize>(args: &Value) -> Result<Vec<String>, String> {
    batch_write_argv(CLI_SLUGS[I], "batch-update", args)
}

fn batch_write_argv(cli: &str, op: &str, args: &Value) -> Result<Vec<String>, String> {
    let inputs = args
        .get("inputs")
        .filter(|v| v.is_array())
        .ok_or_else(|| "missing array argument `inputs`".to_string())?;
    Ok(vec![
        "crm".into(),
        cli.into(),
        op.into(),
        "--inputs".into(),
        serde_json::to_string(inputs).map_err(|e| e.to_string())?,
    ])
}

fn batch_read_argv_for(cli: &'static str) -> fn(&Value) -> Result<Vec<String>, String> {
    dispatch_by_cli!(cli, batch_read_argv_impl)
}

fn batch_read_argv_impl<const I: usize>(args: &Value) -> Result<Vec<String>, String> {
    let ids = args
        .get("ids")
        .and_then(|v| v.as_array())
        .filter(|a| !a.is_empty())
        .ok_or_else(|| "missing non-empty array argument `ids`".to_string())?;
    let mut argv = vec![
        "crm".into(),
        CLI_SLUGS[I].into(),
        "batch-read".into(),
        "--ids".into(),
        join_csv(ids),
    ];
    if let Some(props) = args.get("properties").and_then(|v| v.as_array()) {
        if !props.is_empty() {
            argv.push("--properties".into());
            argv.push(join_csv(props));
        }
    }
    Ok(argv)
}

fn merge_argv_for(cli: &'static str) -> fn(&Value) -> Result<Vec<String>, String> {
    dispatch_by_cli!(cli, merge_argv_impl)
}

fn merge_argv_impl<const I: usize>(args: &Value) -> Result<Vec<String>, String> {
    Ok(vec![
        "crm".into(),
        CLI_SLUGS[I].into(),
        "merge".into(),
        "--primary".into(),
        require_str(args, "primary")?,
        "--secondary".into(),
        require_str(args, "secondary")?,
    ])
}

/// Boolean argument, defaulting to false.
fn flag(args: &Value, key: &str) -> bool {
    args.get(key).and_then(|v| v.as_bool()).unwrap_or(false)
}

fn append_list_args(args: &Value, argv: &mut Vec<String>) {
    if let Some(l) = args.get("limit").and_then(|v| v.as_u64()) {
        argv.push("--limit".into());
        argv.push(l.to_string());
    }
    if let Some(a) = args.get("after").and_then(|v| v.as_str()) {
        argv.push("--after".into());
        argv.push(a.into());
    }
    if let Some(props) = args.get("properties").and_then(|v| v.as_array()) {
        if !props.is_empty() {
            argv.push("--properties".into());
            argv.push(join_csv(props));
        }
    }
    if flag(args, "archived") {
        argv.push("--archived".into());
    }
    if flag(args, "all") {
        argv.push("--all".into());
    }
}

// ---- Non-CRUD tools ----

fn auth_tools() -> Vec<ToolSpec> {
    vec![ToolSpec {
        name: "auth_status",
        description: "Report where the access token comes from and verify it with HubSpot (returns account details). Set `offline` to skip the API call.",
        input_schema: || {
            json!({
                "type": "object",
                "properties": {"offline": {"type": "boolean", "default": false}},
                "additionalProperties": false
            })
        },
        build_argv: |args| {
            let mut argv = vec!["auth".to_string(), "status".to_string()];
            if flag(args, "offline") {
                argv.push("--offline".into());
            }
            Ok(argv)
        },
    }]
}

fn discover_tools() -> Vec<ToolSpec> {
    vec![
        ToolSpec {
            name: "discover_objects",
            description:
                "List every CRM object type supported by this portal (including custom objects).",
            input_schema: || json!({"type": "object", "properties": {}, "additionalProperties": false}),
            build_argv: |_| Ok(vec!["discover".into(), "objects".into()]),
        },
        ToolSpec {
            name: "discover_properties",
            description: "List all properties for a given object type. Required: `object`.",
            input_schema: || {
                json!({
                    "type": "object",
                    "required": ["object"],
                    "properties": {"object": {"type": "string"}},
                    "additionalProperties": false
                })
            },
            build_argv: |args| {
                let o = require_str(args, "object")?;
                Ok(vec!["discover".into(), "properties".into(), o])
            },
        },
        ToolSpec {
            name: "discover_associations",
            description: "List association types (labels and type IDs) between two object types.",
            input_schema: || {
                json!({
                    "type": "object",
                    "required": ["from_object_type", "to_object_type"],
                    "properties": {
                        "from_object_type": {"type": "string", "description": "e.g. contacts"},
                        "to_object_type": {"type": "string", "description": "e.g. companies"}
                    },
                    "additionalProperties": false
                })
            },
            build_argv: |args| {
                Ok(vec![
                    "discover".into(),
                    "associations".into(),
                    require_str(args, "from_object_type")?,
                    require_str(args, "to_object_type")?,
                ])
            },
        },
        ToolSpec {
            name: "discover_rate_limits",
            description: "Return current HubSpot API rate-limit headers seen by this CLI.",
            input_schema: || json!({"type": "object", "properties": {}, "additionalProperties": false}),
            build_argv: |_| Ok(vec!["discover".into(), "rate-limits".into()]),
        },
    ]
}

fn custom_object_extras() -> Vec<ToolSpec> {
    vec![
        ToolSpec {
            name: "crm_custom_objects_list_types",
            description: "List every custom object type defined in the portal.",
            input_schema: || json!({"type": "object", "properties": {}, "additionalProperties": false}),
            build_argv: |_| {
                Ok(vec![
                    "crm".into(),
                    "custom-objects".into(),
                    "list-types".into(),
                ])
            },
        },
        ToolSpec {
            name: "crm_custom_objects_list",
            description: "List records of a custom object type. Required: `type`.",
            input_schema: || {
                json!({
                    "type": "object",
                    "required": ["type"],
                    "properties": {
                        "type": {"type": "string"},
                        "limit": {"type": "integer", "default": 10},
                        "after": {"type": "string"},
                        "properties": {"type": "array", "items": {"type": "string"}}
                    },
                    "additionalProperties": false
                })
            },
            build_argv: |args| {
                let t = require_str(args, "type")?;
                let mut argv = vec!["crm".into(), "custom-objects".into(), "list".into(), t];
                append_list_args(args, &mut argv);
                Ok(argv)
            },
        },
        ToolSpec {
            name: "crm_custom_objects_get",
            description: "Get a custom object record by type + id.",
            input_schema: || {
                json!({
                    "type": "object",
                    "required": ["type", "id"],
                    "properties": {
                        "type": {"type": "string"},
                        "id": {"type": "string"}
                    },
                    "additionalProperties": false
                })
            },
            build_argv: |args| {
                let t = require_str(args, "type")?;
                let id = require_str(args, "id")?;
                Ok(vec![
                    "crm".into(),
                    "custom-objects".into(),
                    "get".into(),
                    t,
                    id,
                ])
            },
        },
        ToolSpec {
            name: "crm_custom_objects_create",
            description: "Create a custom object record.",
            input_schema: || {
                json!({
                    "type": "object",
                    "required": ["type", "properties"],
                    "properties": {
                        "type": {"type": "string"},
                        "properties": {"type": "object"}
                    },
                    "additionalProperties": false
                })
            },
            build_argv: |args| {
                let t = require_str(args, "type")?;
                let props = require_obj(args, "properties")?;
                Ok(vec![
                    "crm".into(),
                    "custom-objects".into(),
                    "create".into(),
                    t,
                    "--properties".into(),
                    serde_json::to_string(&props).map_err(|e| e.to_string())?,
                ])
            },
        },
        ToolSpec {
            name: "crm_custom_objects_update",
            description: "Update a custom object record.",
            input_schema: || {
                json!({
                    "type": "object",
                    "required": ["type", "id", "properties"],
                    "properties": {
                        "type": {"type": "string"},
                        "id": {"type": "string"},
                        "properties": {"type": "object"}
                    },
                    "additionalProperties": false
                })
            },
            build_argv: |args| {
                let t = require_str(args, "type")?;
                let id = require_str(args, "id")?;
                let props = require_obj(args, "properties")?;
                Ok(vec![
                    "crm".into(),
                    "custom-objects".into(),
                    "update".into(),
                    t,
                    id,
                    "--properties".into(),
                    serde_json::to_string(&props).map_err(|e| e.to_string())?,
                ])
            },
        },
        ToolSpec {
            name: "crm_custom_objects_delete",
            description: "Delete a custom object record.",
            input_schema: || {
                json!({
                    "type": "object",
                    "required": ["type", "id"],
                    "properties": {
                        "type": {"type": "string"},
                        "id": {"type": "string"}
                    },
                    "additionalProperties": false
                })
            },
            build_argv: |args| {
                let t = require_str(args, "type")?;
                let id = require_str(args, "id")?;
                Ok(vec![
                    "crm".into(),
                    "custom-objects".into(),
                    "delete".into(),
                    t,
                    id,
                    "--yes".into(),
                ])
            },
        },
    ]
}

fn association_tools() -> Vec<ToolSpec> {
    vec![
        ToolSpec {
            name: "crm_associations_list",
            description: "List associations from `from_type:from_id` to objects of `to_type`.",
            input_schema: || {
                json!({
                    "type": "object",
                    "required": ["from_type", "from_id", "to_type"],
                    "properties": {
                        "from_type": {"type": "string"},
                        "from_id": {"type": "string"},
                        "to_type": {"type": "string"}
                    },
                    "additionalProperties": false
                })
            },
            build_argv: |args| {
                let ft = require_str(args, "from_type")?;
                let fi = require_str(args, "from_id")?;
                let tt = require_str(args, "to_type")?;
                Ok(vec![
                    "crm".into(),
                    "associations".into(),
                    "list".into(),
                    ft,
                    fi,
                    tt,
                ])
            },
        },
        ToolSpec {
            name: "crm_associations_create",
            description: "Create an association between two CRM objects. Without `association_type` HubSpot's default association is used.",
            input_schema: || {
                json!({
                    "type": "object",
                    "required": ["from_type", "from_id", "to_type", "to_id"],
                    "properties": {
                        "from_type": {"type": "string"},
                        "from_id": {"type": "string"},
                        "to_type": {"type": "string"},
                        "to_id": {"type": "string"},
                        "association_type": {"type": "string", "description": "Type ID (HubSpot-defined) or CATEGORY:ID, e.g. USER_DEFINED:12"},
                        "dry_run": {"type": "boolean", "default": false, "description": "Return the request(s) that would be sent without sending them"}
                    },
                    "additionalProperties": false
                })
            },
            build_argv: |args| {
                let ft = require_str(args, "from_type")?;
                let fi = require_str(args, "from_id")?;
                let tt = require_str(args, "to_type")?;
                let ti = require_str(args, "to_id")?;
                let mut argv = vec![
                    "crm".into(),
                    "associations".into(),
                    "create".into(),
                    ft,
                    fi,
                    tt,
                    ti,
                ];
                if let Some(t) = args.get("association_type").and_then(|v| v.as_str()) {
                    argv.push("--association-type".into());
                    argv.push(t.into());
                }
                Ok(argv)
            },
        },
        ToolSpec {
            name: "crm_associations_delete",
            description: "Delete an association between two CRM objects.",
            input_schema: || {
                json!({
                    "type": "object",
                    "required": ["from_type", "from_id", "to_type", "to_id"],
                    "properties": {
                        "from_type": {"type": "string"},
                        "from_id": {"type": "string"},
                        "to_type": {"type": "string"},
                        "to_id": {"type": "string"}
                    },
                    "additionalProperties": false
                })
            },
            build_argv: |args| {
                let ft = require_str(args, "from_type")?;
                let fi = require_str(args, "from_id")?;
                let tt = require_str(args, "to_type")?;
                let ti = require_str(args, "to_id")?;
                Ok(vec![
                    "crm".into(),
                    "associations".into(),
                    "delete".into(),
                    ft,
                    fi,
                    tt,
                    ti,
                ])
            },
        },
        ToolSpec {
            name: "crm_associations_types",
            description: "List available association types between two object types.",
            input_schema: || {
                json!({
                    "type": "object",
                    "required": ["from_type", "to_type"],
                    "properties": {
                        "from_type": {"type": "string"},
                        "to_type": {"type": "string"}
                    },
                    "additionalProperties": false
                })
            },
            build_argv: |args| {
                let ft = require_str(args, "from_type")?;
                let tt = require_str(args, "to_type")?;
                Ok(vec![
                    "crm".into(),
                    "associations".into(),
                    "types".into(),
                    ft,
                    tt,
                ])
            },
        },
    ]
}

fn property_tools() -> Vec<ToolSpec> {
    vec![
        ToolSpec {
            name: "crm_properties_list",
            description: "List properties for an object type.",
            input_schema: || {
                json!({
                    "type": "object",
                    "required": ["object_type"],
                    "properties": {"object_type": {"type": "string"}},
                    "additionalProperties": false
                })
            },
            build_argv: |args| {
                let ot = require_str(args, "object_type")?;
                Ok(vec!["crm".into(), "properties".into(), "list".into(), ot])
            },
        },
        ToolSpec {
            name: "crm_properties_get",
            description: "Get a single property definition.",
            input_schema: || {
                json!({
                    "type": "object",
                    "required": ["object_type", "property_name"],
                    "properties": {
                        "object_type": {"type": "string"},
                        "property_name": {"type": "string"}
                    },
                    "additionalProperties": false
                })
            },
            build_argv: |args| {
                let ot = require_str(args, "object_type")?;
                let pn = require_str(args, "property_name")?;
                Ok(vec![
                    "crm".into(),
                    "properties".into(),
                    "get".into(),
                    ot,
                    pn,
                ])
            },
        },
    ]
}

fn pipeline_tools() -> Vec<ToolSpec> {
    vec![
        ToolSpec {
            name: "crm_pipelines_list",
            description: "List pipelines for deals or tickets.",
            input_schema: || {
                json!({
                    "type": "object",
                    "required": ["object_type"],
                    "properties": {"object_type": {"type": "string", "enum": ["deals", "tickets"]}},
                    "additionalProperties": false
                })
            },
            build_argv: |args| {
                let ot = require_str(args, "object_type")?;
                Ok(vec!["crm".into(), "pipelines".into(), "list".into(), ot])
            },
        },
        ToolSpec {
            name: "crm_pipelines_get",
            description: "Get a pipeline by ID.",
            input_schema: || {
                json!({
                    "type": "object",
                    "required": ["object_type", "pipeline_id"],
                    "properties": {
                        "object_type": {"type": "string", "enum": ["deals", "tickets"]},
                        "pipeline_id": {"type": "string"}
                    },
                    "additionalProperties": false
                })
            },
            build_argv: |args| {
                let ot = require_str(args, "object_type")?;
                let pid = require_str(args, "pipeline_id")?;
                Ok(vec![
                    "crm".into(),
                    "pipelines".into(),
                    "get".into(),
                    ot,
                    pid,
                ])
            },
        },
        ToolSpec {
            name: "crm_pipelines_stages",
            description: "List stages in a pipeline.",
            input_schema: || {
                json!({
                    "type": "object",
                    "required": ["object_type", "pipeline_id"],
                    "properties": {
                        "object_type": {"type": "string", "enum": ["deals", "tickets"]},
                        "pipeline_id": {"type": "string"}
                    },
                    "additionalProperties": false
                })
            },
            build_argv: |args| {
                let ot = require_str(args, "object_type")?;
                let pid = require_str(args, "pipeline_id")?;
                Ok(vec![
                    "crm".into(),
                    "pipelines".into(),
                    "stages".into(),
                    ot,
                    pid,
                ])
            },
        },
    ]
}

fn owner_tools() -> Vec<ToolSpec> {
    vec![
        ToolSpec {
            name: "crm_owners_list",
            description: "List HubSpot owners (users who can be assigned to records).",
            input_schema: || json!({"type": "object", "properties": {}, "additionalProperties": false}),
            build_argv: |_| Ok(vec!["crm".into(), "owners".into(), "list".into()]),
        },
        ToolSpec {
            name: "crm_owners_get",
            description: "Get a single owner by ID.",
            input_schema: || {
                json!({
                    "type": "object",
                    "required": ["id"],
                    "properties": {"id": {"type": "string"}},
                    "additionalProperties": false
                })
            },
            build_argv: |args| {
                let id = require_str(args, "id")?;
                Ok(vec!["crm".into(), "owners".into(), "get".into(), id])
            },
        },
    ]
}

// ---- helpers ----

fn require_str(args: &Value, key: &str) -> Result<String, String> {
    args.get(key)
        .and_then(|v| v.as_str())
        .map(|s| s.to_string())
        .ok_or_else(|| format!("missing or non-string argument: {}", key))
}

fn require_obj(args: &Value, key: &str) -> Result<Value, String> {
    let v = args
        .get(key)
        .ok_or_else(|| format!("missing argument: {}", key))?;
    if !v.is_object() {
        return Err(format!("argument `{}` must be a JSON object", key));
    }
    Ok(v.clone())
}

fn join_csv(values: &[Value]) -> String {
    values
        .iter()
        .filter_map(|v| v.as_str())
        .collect::<Vec<_>>()
        .join(",")
}

/// Leak a `String` into a `'static str`. Used at startup to materialise
/// per-object tool names/descriptions; call count is bounded (~50).
fn leak(s: String) -> &'static str {
    Box::leak(s.into_boxed_str())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every tool's argv must parse with the real CLI definition, so MCP
    /// and CLI cannot drift apart.
    #[test]
    fn every_tool_builds_argv_the_cli_accepts() {
        use clap::Parser;
        let sample = json!({
            "id": "1",
            "properties": {"email": "a@example.com"},
            "inputs": [{"id": "1", "properties": {"email": "a@example.com"}}],
            "ids": ["1", "2"],
            "primary": "1",
            "secondary": "2",
            "object": "contacts",
            "object_type": "p_custom",
            "type": "p_custom",
            "from_type": "contacts",
            "from_id": "1",
            "to_type": "companies",
            "to_id": "2",
            "association_type": "USER_DEFINED:5",
            "from_object_type": "contacts",
            "from_object_id": "1",
            "to_object_type": "companies",
            "to_object_id": "2",
            "pipeline_id": "default",
            "property_name": "email",
            "query": "x",
            "all": true,
            "offline": true
        });
        let mut failures = Vec::new();
        for tool in all_tools() {
            let argv = match (tool.build_argv)(&sample) {
                Ok(a) => a,
                Err(e) => {
                    failures.push(format!("{}: {}", tool.name, e));
                    continue;
                }
            };
            let mut full = vec!["hubspot".to_string(), "--output".into(), "json".into()];
            full.extend(argv);
            if let Err(e) = crate::cli::Cli::try_parse_from(&full) {
                failures.push(format!("{}: {:?}: {}", tool.name, full, e));
            }
        }
        assert!(failures.is_empty(), "{}", failures.join("\n"));
    }

    #[test]
    fn tool_set_matches_cli_capabilities() {
        let names: Vec<&str> = all_tools().iter().map(|t| t.name).collect();
        assert!(names.contains(&"crm_contacts_search"));
        assert!(!names.contains(&"crm_quotes_search"));
        assert!(!names.contains(&"crm_line_items_search"));
        assert!(names.contains(&"crm_contacts_batch_create"));
        assert!(names.contains(&"crm_deals_merge"));
        assert!(!names.contains(&"crm_quotes_batch_create"));
    }

    #[test]
    fn test_object_slugs_in_sync() {
        // Every OBJECTS.cli must exist in CLI_SLUGS at the same index,
        // otherwise dispatch_by_cli! could hit unreachable!.
        assert_eq!(OBJECTS.len(), CLI_SLUGS.len());
        for (i, obj) in OBJECTS.iter().enumerate() {
            assert_eq!(
                obj.cli, CLI_SLUGS[i],
                "OBJECTS[{}].cli ('{}') does not match CLI_SLUGS[{}] ('{}')",
                i, obj.cli, i, CLI_SLUGS[i]
            );
        }
    }
}

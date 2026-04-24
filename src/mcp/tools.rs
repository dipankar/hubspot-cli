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
pub fn all_tools() -> Vec<ToolSpec> {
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
pub fn find_tool(name: &str) -> Option<ToolSpec> {
    all_tools().into_iter().find(|t| t.name == name)
}

/// CRM object descriptor. `(cli_slug, tool_slug, display)`.
struct ObjectDesc {
    /// How the CLI spells it (`contacts`, `line-items`, ...).
    cli: &'static str,
    /// How the tool name spells it (`contacts`, `line_items`, ...).
    tool: &'static str,
    /// Human-readable singular description (for tool summaries).
    noun: &'static str,
}

const OBJECTS: &[ObjectDesc] = &[
    ObjectDesc {
        cli: "contacts",
        tool: "contacts",
        noun: "contact",
    },
    ObjectDesc {
        cli: "companies",
        tool: "companies",
        noun: "company",
    },
    ObjectDesc {
        cli: "deals",
        tool: "deals",
        noun: "deal",
    },
    ObjectDesc {
        cli: "tickets",
        tool: "tickets",
        noun: "ticket",
    },
    ObjectDesc {
        cli: "products",
        tool: "products",
        noun: "product",
    },
    ObjectDesc {
        cli: "quotes",
        tool: "quotes",
        noun: "quote",
    },
    ObjectDesc {
        cli: "line-items",
        tool: "line_items",
        noun: "line item",
    },
];

/// Build the eight CRUD + search tools for a standard CRM object type.
fn crud_tools_for(obj: &'static ObjectDesc) -> Vec<ToolSpec> {
    vec![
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
            input_schema: create_schema,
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
        ToolSpec {
            name: leak(format!("crm_{}_search", obj.tool)),
            description: leak(format!(
                "Search {}s. Use `query` for simple searches or `filter_groups` (JSON) for complex filters.",
                obj.noun
            )),
            input_schema: search_schema,
            build_argv: search_argv_for(obj.cli),
        },
    ]
}

// ---- Schemas (returned as `fn()` pointers, so closures aren't allowed). ----

fn list_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "limit": {"type": "integer", "minimum": 1, "maximum": 100, "default": 10},
            "after": {"type": "string", "description": "Pagination cursor from previous response"},
            "properties": {"type": "array", "items": {"type": "string"}, "description": "Extra property names to include"},
            "archived": {"type": "boolean", "default": false}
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
            "associate": {"type": "array", "items": {"type": "string"}, "description": "`type:id` pairs"}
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
            "properties": {"type": "object"}
        },
        "additionalProperties": false
    })
}

fn delete_schema() -> Value {
    json!({
        "type": "object",
        "required": ["id"],
        "properties": {"id": {"type": "string"}},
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
            "limit": {"type": "integer", "default": 10},
            "after": {"type": "string"}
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
    if let Some(assoc) = args.get("associate").and_then(|v| v.as_array()) {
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
    Ok(argv)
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
    if args
        .get("archived")
        .and_then(|v| v.as_bool())
        .unwrap_or(false)
    {
        argv.push("--archived".into());
    }
}

// ---- Non-CRUD tools ----

fn auth_tools() -> Vec<ToolSpec> {
    vec![ToolSpec {
        name: "auth_status",
        description: "Return whether a HubSpot access token is configured for the active profile.",
        input_schema: || json!({"type": "object", "properties": {}, "additionalProperties": false}),
        build_argv: |_| Ok(vec!["auth".into(), "status".into()]),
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
            description: "List association types available for a given object type.",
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
                Ok(vec!["discover".into(), "associations".into(), o])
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
            description: "Create an association between two CRM objects.",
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
                    "create".into(),
                    ft,
                    fi,
                    tt,
                    ti,
                ])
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

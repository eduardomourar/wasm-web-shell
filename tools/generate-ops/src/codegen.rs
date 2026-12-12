use crate::model::{FieldType, SmithyModel};

pub fn to_snake(s: &str) -> String {
    s.replace('-', "_")
}

pub fn to_pascal(s: &str) -> String {
    s.split('-')
        .map(|w| {
            let mut c = w.chars();
            match c.next() {
                None => String::new(),
                Some(f) => f.to_uppercase().to_string() + c.as_str(),
            }
        })
        .collect()
}

/// Insert new `pub mod` declarations into an existing `mod.rs`, keeping the
/// established alphabetical convention and the trailing
/// `#[cfg(test)] mod tests;` block intact.
pub fn insert_mod_entries(existing: &str, new_ops: &[String]) -> String {
    let has_tests = existing.contains("mod tests;");
    let mut mods: Vec<String> = existing
        .lines()
        .filter(|l| l.starts_with("pub mod "))
        .map(|l| l.to_string())
        .collect();
    for op in new_ops {
        let line = format!("pub mod {};", to_snake(op));
        if !mods.contains(&line) {
            mods.push(line);
        }
    }
    mods.sort();
    mods.dedup();

    let mut out = mods.join("\n");
    out.push('\n');
    if has_tests {
        out.push_str("\n#[cfg(test)]\nmod tests;\n");
    }
    out
}

/// Insert new operation wiring (imports, enum variants, dispatch arms) into
/// an existing `commands.rs`. Returns `None` if the expected structure (one
/// `<Service>Commands` enum, the inner dispatch match, the `use anyhow`
/// anchor) isn't found exactly as expected, so the caller can fall back to
/// leaving the file for manual wiring rather than risk corrupting it.
pub fn insert_commands_entries(
    existing: &str,
    service: &str,
    sdk: &str,
    service_id: &str,
    new_ops: &[String],
) -> Option<String> {
    let pascal_service = to_pascal(service);
    let enum_name = format!("{pascal_service}Commands");
    let enum_decl = format!("enum {enum_name} {{");

    if existing.matches(&enum_decl).count() != 1 {
        return None;
    }

    let import_anchor = "use anyhow::{Error, Result};";
    if !existing.contains(import_anchor) {
        return None;
    }

    let arm_anchor = "\n                },\n            };\n";
    if existing.matches(arm_anchor).count() != 1 {
        return None;
    }

    let service_mod = crate::services::service_dir(service);
    let mut out = existing.to_string();

    // 1. Imports — right before `use anyhow::{Error, Result};`. Skip any op
    // whose struct name already appears wired into this enum, so re-running
    // after a partial/retried generation never duplicates entries.
    let mut import_lines = String::new();
    let mut pending: Vec<&String> = Vec::new();
    for op in new_ops {
        let struct_name = to_pascal(op);
        let variant_line = format!("    {struct_name}({struct_name}),\n");
        if out.contains(&variant_line) {
            continue;
        }
        pending.push(op);
        let fn_name = to_snake(op);
        import_lines
            .push_str(&format!("use crate::{service_mod}::{fn_name}::{{{struct_name}, {fn_name}}};\n"));
    }
    if pending.is_empty() {
        return Some(out);
    }
    out = out.replacen(import_anchor, &format!("{import_lines}{import_anchor}"), 1);

    // 2. Enum variants — right before the enum's closing brace.
    let enum_start = out.find(&enum_decl)? + enum_decl.len();
    let enum_close = enum_start + out[enum_start..].find("\n}")? + 1;
    let mut variant_lines = String::new();
    for op in &pending {
        let struct_name = to_pascal(op);
        variant_lines.push_str(&format!("    {struct_name}({struct_name}),\n"));
    }
    out.insert_str(enum_close, &variant_lines);

    // 3. Dispatch arms — right before the inner match's closing `},`.
    let arm_pos = out.find(arm_anchor)?;
    let mut arm_lines = String::new();
    for op in &pending {
        let fn_name = to_snake(op);
        let struct_name = to_pascal(op);
        arm_lines.push_str(&format!(
            "                    {enum_name}::{struct_name}(cfg) => run_json_command!(\n                        \"{service_id}\",\n                        base_opts,\n                        {sdk}::Client,\n                        cfg,\n                        {fn_name}\n                    ),\n"
        ));
    }
    out.insert_str(arm_pos + 1, &arm_lines);

    Some(out)
}

/// Generate a single operation file.
pub fn generate_operation(
    sdk: &str,
    service: &str,
    operation: &str,
    model: Option<&SmithyModel>,
) -> String {
    let struct_name = to_pascal(operation);
    let fn_name = to_snake(operation);

    let input_fields = model.map(|m| m.input_fields(operation)).unwrap_or_default();
    let output_fields = model
        .map(|m| m.output_fields(operation))
        .unwrap_or_default();

    // Filter input fields: skip NestedObject, DeepNested, Timestamp
    let usable_inputs: Vec<_> = input_fields
        .iter()
        .filter(|f| match &f.shape_type {
            FieldType::NestedObject | FieldType::DeepNested | FieldType::Timestamp => false,
            FieldType::List(inner) => !matches!(
                **inner,
                FieldType::NestedObject | FieldType::DeepNested | FieldType::Timestamp
            ),
            _ => true,
        })
        .collect();

    // Struct fields
    let struct_fields = if usable_inputs.is_empty() {
        "#[arg(long)]\n    pub max_results: Option<i32>,\n".to_string()
    } else {
        usable_inputs
            .iter()
            .map(|f| {
                let is_required = f.required;
                let rust_type = f.shape_type.to_rust_type(is_required);
                let doc = if f.doc.is_empty() { &f.name } else { &f.doc };
                format!(
                    "/// {doc}\n    #[arg(long)]\n    pub {}: {rust_type},\n",
                    f.rust_name
                )
            })
            .collect::<String>()
    };

    // Generate builder args
    let builder_args = usable_inputs
        .iter()
        .map(|f| {
            let rn = &f.rust_name;
            let is_required = f.required;
            match (&f.shape_type, is_required) {
                (FieldType::Boolean, true) => format!(
                    "req = req.{rn}(args.{rn});\n"
                ),
                (FieldType::Boolean, false) => format!(
                    "if let Some(val) = args.{rn} {{\nreq = req.{rn}(val);\n    }}\n"
                ),
                (FieldType::Integer | FieldType::Long, true) => format!(
                    "req = req.{rn}(args.{rn});\n"
                ),
                (FieldType::Integer | FieldType::Long, false) => format!(
                    "if let Some(val) = args.{rn} {{\nreq = req.{rn}(val);\n    }}\n"
                ),
                (FieldType::List(inner), true) if **inner == FieldType::Enum => format!(
                    "req = req.set_{rn}(Some(args.{rn}.into_iter().map(|s| s.as_str().into()).collect()));\n"
                ),
                (FieldType::List(inner), false) if **inner == FieldType::Enum => format!(
                    "if let Some(val) = args.{rn} {{\nreq = req.set_{rn}(Some(val.into_iter().map(|s| s.as_str().into()).collect()));\n    }}\n"
                ),
                (FieldType::List(_), true) => format!(
                    "req = req.set_{rn}(Some(args.{rn}));\n"
                ),
                (FieldType::List(_), false) => format!(
                    "if let Some(val) = args.{rn} {{\nreq = req.set_{rn}(Some(val));\n    }}\n"
                ),
                (FieldType::Enum, true) => format!(
                    "req = req.{rn}(args.{rn}.as_str().into());\n"
                ),
                (FieldType::Enum, false) => format!(
                    "if let Some(ref val) = args.{rn} {{\nreq = req.{rn}(val.as_str().into());\n    }}\n"
                ),
                (_, true) => format!(
                    "req = req.{rn}(&args.{rn});\n"
                ),
                (_, false) => format!(
                    "if let Some(ref val) = args.{rn} {{\nreq = req.{rn}(val);\n    }}\n"
                ),
            }
        })
        .collect::<String>();

    // Response body
    let response_body = generate_response_body(&output_fields, operation, model);

    format!(
        r#"use anyhow::{{Error, Result}};
use {sdk}::Client;
use clap::Args;

/// Arguments for `{service} {operation}`.
#[derive(Debug, Clone, Args)]
pub struct {struct_name} {{
{struct_fields}}}

/// Execute `{service} {operation}`.
pub(crate) async fn {fn_name}(
    client: &Client,
    args: {struct_name},
) -> Result<serde_json::Value, Error> {{
  tracing::debug!("Preparing `{struct_name}` operation to AWS SDK");
  let mut req = client.{fn_name}();
{builder_args}  let resp = req.send().await?;
{response_body}
}}
"#
    )
}

fn generate_response_body(
    output_fields: &[crate::model::ShapeField],
    operation: &str,
    model: Option<&SmithyModel>,
) -> String {
    if output_fields.is_empty() {
        return "Ok(serde_json::json!({}))".to_string();
    }

    let fields_json: Vec<String> = output_fields
        .iter()
        .filter(|f| f.shape_type != FieldType::DeepNested)
        .map(|f| {
            let rn = escape_rust_keyword(&f.rust_name);
            let jk = to_camel_case(&f.name);
            match &f.shape_type {
                FieldType::String => format!("\"{jk}\": resp.{rn}(),"),
                FieldType::Timestamp => {
                    format!("\"{jk}\": resp.{rn}().map(|v| v.to_string()),")
                }
                FieldType::Enum => {
                    format!("\"{jk}\": resp.{rn}().map(|v| v.as_str()),")
                }
                FieldType::Integer | FieldType::Long => {
                    format!("\"{jk}\": resp.{rn}(),")
                }
                FieldType::Boolean => format!("\"{jk}\": resp.{rn}(),"),
                FieldType::List(inner) if **inner == FieldType::Enum => {
                    format!("\"{jk}\": resp.{rn}().iter().map(|e| e.as_str()).collect::<Vec<_>>(),")
                }
                FieldType::List(inner)
                    if matches!(
                        **inner,
                        FieldType::String | FieldType::Integer | FieldType::Long
                    ) =>
                {
                    // Simple list of scalars — keep as-is
                    format!("\"{jk}\": resp.{rn}(),")
                }
                FieldType::List(_) => {
                    generate_nested_field(&f.rust_name, &jk, &f.name, operation, model)
                }
                FieldType::NestedObject => {
                    // Single nested struct (not a list) — use pretty Debug
                    format!("\"{jk}\": format!(\"{{:#?}}\", resp.{rn}()),")
                }
                _ => format!("\"{jk}\": resp.{rn}().map(|v| v.to_string()),"),
            }
        })
        .collect();

    if fields_json.is_empty() {
        "Ok(serde_json::json!({}))".to_string()
    } else {
        let joined = fields_json.join("\n");
        format!("Ok(serde_json::json!({{\n{joined}\n    }}))")
    }
}

/// Generate code for a nested list/object field in the response.
/// Expands scalar fields from the nested struct using the Smithy model.
fn generate_nested_field(
    rust_name: &str,
    json_key: &str,
    smithy_name: &str,
    operation: &str,
    model: Option<&SmithyModel>,
) -> String {
    let rn = escape_rust_keyword(rust_name);
    if let Some(m) = model {
        let nested = m.nested_shape_fields(operation, smithy_name);
        if !nested.is_empty() {
            let inner_fields: Vec<String> = nested
                .iter()
                .filter(|nf| {
                    // Skip required enums — SDK returns &Enum (not Option) which is incompatible with .map()
                    !(nf.shape_type == FieldType::Enum && nf.required)
                })
                .map(|nf| {
                    let nrn = escape_rust_keyword(&nf.rust_name);
                    let nk = to_camel_case(&nf.name);
                    match &nf.shape_type {
                        FieldType::Timestamp if nf.required => {
                            format!("\"{nk}\": v.{nrn}().to_string(),")
                        }
                        FieldType::Timestamp => {
                            format!("\"{nk}\": v.{nrn}().map(|t| t.to_string()),")
                        }
                        FieldType::Enum => {
                            format!("\"{nk}\": v.{nrn}().map(|e| e.as_str()),")
                        }
                        FieldType::List(inner) if **inner == FieldType::Enum => {
                            format!("\"{nk}\": v.{nrn}().iter().map(|e| e.as_str()).collect::<Vec<_>>(),")
                        }
                        FieldType::List(inner) if matches!(**inner, FieldType::NestedObject) => {
                            format!("\"{nk}\": v.{nrn}().iter().map(|e| format!(\"{{:?}}\", e)).collect::<Vec<_>>(),")
                        }
                        FieldType::List(_) => {
                            format!("\"{nk}\": v.{nrn}().iter().map(|e| format!(\"{{:?}}\", e)).collect::<Vec<_>>(),")
                        }
                        _ => format!("\"{nk}\": v.{nrn}(),"),
                    }
                })
                .collect();

            let inner = inner_fields.join("\n");
            return format!(
                "\"{json_key}\": resp.{rn}().iter().map(|v| serde_json::json!({{\n{inner}\n    }})).collect::<Vec<_>>(),",
            );
        }
    }
    // Fallback for single nested objects (not lists)
    format!("\"{json_key}\": format!(\"{{:?}}\", resp.{rn}()),")
}

fn to_camel_case(s: &str) -> String {
    // If the whole string is uppercase (acronym like "ID", "ARN"), lowercase it entirely
    if s.chars().all(|c| c.is_uppercase() || !c.is_alphabetic()) {
        return s.to_lowercase();
    }

    // Split into words respecting acronyms:
    // "DNSName" -> ["DNS", "Name"]
    // "DBInstances" -> ["DB", "Instances"]
    // "LoadBalancerARN" -> ["Load", "Balancer", "ARN"]
    let chars: Vec<char> = s.chars().collect();
    let mut words: Vec<String> = Vec::new();
    let mut start = 0;

    for i in 1..chars.len() {
        let prev_upper = chars[i - 1].is_uppercase();
        let curr_upper = chars[i].is_uppercase();
        let curr_lower = chars[i].is_lowercase();

        // Boundary: lowercase followed by uppercase (camelCase)
        if !prev_upper && curr_upper {
            words.push(chars[start..i].iter().collect());
            start = i;
        }
        // Boundary: uppercase followed by uppercase then lowercase (end of acronym)
        // e.g. in "DNSName", at 'N' (index 2): chars[1]='N' upper, chars[2]='S' upper — no split
        //      at 'N' (index 3): chars[2]='S' upper, chars[3]='N' upper, chars[4]='a' lower → split before index 3
        // A trailing lowercase "s" is a plural suffix on the acronym itself
        // ("VPCs" -> "vpcs", not "vpCs"), not the start of a new word.
        else if i >= 2
            && prev_upper
            && curr_upper
            && i + 1 < chars.len()
            && chars[i + 1].is_lowercase()
            && !(i + 2 == chars.len() && chars[i + 1] == 's')
        {
            words.push(chars[start..i].iter().collect());
            start = i;
        }
        // Boundary: last char in all-upper sequence at end of string
        // (same trailing-plural-"s" exception as above).
        else if prev_upper
            && curr_lower
            && i - start > 1
            && !(i + 1 == chars.len() && chars[i] == 's')
        {
            words.push(chars[start..i - 1].iter().collect());
            start = i - 1;
        }
    }
    // Push remaining
    if start < chars.len() {
        words.push(chars[start..].iter().collect());
    }

    // Join: first word lowercase, rest capitalize only first letter
    let mut result = String::new();
    for (i, word) in words.iter().enumerate() {
        if i == 0 {
            result.push_str(&word.to_lowercase());
        } else {
            let mut wchars = word.chars();
            if let Some(first) = wchars.next() {
                result.push(first.to_uppercase().next().unwrap());
                for c in wchars {
                    result.push(c.to_lowercase().next().unwrap());
                }
            }
        }
    }
    if result.is_empty() {
        s.to_lowercase()
    } else {
        result
    }
}

/// Escape Rust reserved keywords with r# prefix.
fn escape_rust_keyword(name: &str) -> String {
    match name {
        "type" | "match" | "move" | "ref" | "self" | "super" | "use" | "mod" | "fn" | "pub"
        | "let" | "mut" | "return" | "if" | "else" | "for" | "while" | "loop" | "break"
        | "continue" | "struct" | "enum" | "trait" | "impl" | "where" | "async" | "await"
        | "dyn" | "static" | "const" | "extern" | "crate" | "as" | "in" | "box" | "yield" => {
            format!("r#{name}")
        }
        _ => name.to_string(),
    }
}

//! Profile-aware repository selection and per-agent skill discovery.

use ah_core::{Profile, RepoConfig};
use anyhow::{Context, Result};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct ProfileSelection {
    pub profile: Profile,
    pub repositories: Vec<RepoConfig>,
}

impl ProfileSelection {
    /// Repositories for `profile` (plan §3): `core` has none; an empty `profiles` list means
    /// every profile that has repositories (developer and lead).
    pub fn from_config(config: &ah_core::AgentHomeConfig, profile: Profile) -> Self {
        let repositories = config
            .repos
            .iter()
            .filter(|_| profile != Profile::Core)
            .filter(|repo| repo.profiles.is_empty() || repo.profiles.contains(&profile))
            .cloned()
            .collect();
        Self {
            profile,
            repositories,
        }
    }

    pub fn from_name(config: &ah_core::AgentHomeConfig, name: &str) -> anyhow::Result<Self> {
        let profile = match name {
            "core" => Profile::Core,
            "developer" => Profile::Developer,
            "lead" => Profile::Lead,
            _ => anyhow::bail!("unsupported Vesica profile: {name}"),
        };
        Ok(Self::from_config(config, profile))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Skill {
    pub name: String,
    pub source: PathBuf,
}

/// Discover skill directories that contain a `SKILL.md`, in stable name order.
pub fn discover_skills(root: &Path) -> Result<Vec<Skill>> {
    if !root.exists() {
        return Ok(Vec::new());
    }
    let mut skills = Vec::new();
    for item in std::fs::read_dir(root)
        .with_context(|| format!("reading skills directory {}", root.display()))?
    {
        let item = item?;
        let path = item.path();
        if path.is_dir() && path.join("SKILL.md").is_file() {
            let name = item.file_name().into_string().map_err(|_| {
                anyhow::anyhow!(
                    "skill directory name is not valid UTF-8: {}",
                    path.display()
                )
            })?;
            skills.push(Skill { name, source: path });
        }
    }
    skills.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(skills)
}
/// A neutral, content-free role specification consumed by supported renderers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Role {
    pub name: String,
    pub description: String,
    pub prompt: String,
    /// OpenCode-specific frontmatter overrides, serialized as YAML key-value lines.
    pub opencode: Option<String>,
}

#[derive(Debug, Deserialize)]
struct RoleFrontmatter {
    name: String,
    description: String,
    #[serde(flatten)]
    extra: BTreeMap<String, serde_yaml::Value>,
}

/// Discover role documents with canonical neutral frontmatter (`name`, `description`) and
/// the Markdown body as prompt. `README.md` in the role directory is documentation, not a role.
/// Optional `opencode` settings are rendered only for OpenCode.
pub fn discover_roles(root: &Path) -> Result<Vec<Role>> {
    if !root.exists() {
        return Ok(Vec::new());
    }
    let mut roles = Vec::new();
    for item in std::fs::read_dir(root)
        .with_context(|| format!("reading roles directory {}", root.display()))?
    {
        let item = item?;
        let path = item.path();
        if !path.is_file() || path.extension().and_then(|ext| ext.to_str()) != Some("md") {
            continue;
        }
        if path
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| name.eq_ignore_ascii_case("README.md"))
        {
            continue;
        }
        let text = std::fs::read_to_string(&path)
            .with_context(|| format!("reading role {}", path.display()))?;
        let (role, _) =
            parse_role(&text).with_context(|| format!("invalid role {}", path.display()))?;
        roles.push(role);
    }
    roles.sort_by(|a, b| a.name.cmp(&b.name));
    let mut names = std::collections::BTreeSet::new();
    for role in &roles {
        if !names.insert(role.name.as_str()) {
            anyhow::bail!("duplicate role name `{}` in {}", role.name, root.display());
        }
    }
    Ok(roles)
}

/// OpenCode accepts `tools` as an object mapping tool IDs to booleans; Claude-style lists are
/// allowlists. Map the supported Claude names to the pinned OpenCode v1 tool IDs and deny all
/// other tools first. Native OpenCode maps are validated but their keys and values are untouched.
fn normalize_tools(tools: &mut serde_yaml::Value) -> Result<()> {
    match tools {
        serde_yaml::Value::Sequence(items) => {
            let mut enabled = BTreeMap::from([("*".to_owned(), false)]);
            for item in items {
                let name = item
                    .as_str()
                    .context("role `tools` entries must be strings")?;
                let name = name.trim();
                if name.is_empty() {
                    anyhow::bail!("role `tools` entries must not be empty");
                }
                let tool_id = match name {
                    "Read" | "read" => "read",
                    "Grep" | "grep" => "grep",
                    "Glob" | "glob" => "glob",
                    _ => anyhow::bail!(
                        "unknown Claude-style role tool `{name}`; supported names are Read, Grep and Glob"
                    ),
                };
                if enabled.insert(tool_id.to_owned(), true).is_some() {
                    anyhow::bail!(
                        "role `tools` entries collide after OpenCode name mapping at `{tool_id}`"
                    );
                }
            }
            *tools = serde_yaml::to_value(enabled)?;
        }
        serde_yaml::Value::Mapping(entries) => {
            for (key, value) in entries.iter() {
                if key.as_str().is_none() {
                    anyhow::bail!("role `tools` keys must be strings");
                }
                if !matches!(value, serde_yaml::Value::Bool(_)) {
                    anyhow::bail!("role `tools` values must be booleans");
                }
            }
        }
        serde_yaml::Value::Null => {}
        _ => anyhow::bail!(
            "role `tools` must be a list of tool names or a mapping of tool names to booleans"
        ),
    }
    Ok(())
}

fn parse_role(text: &str) -> Result<(Role, String)> {
    let normalized = text
        .strip_prefix('\u{feff}')
        .unwrap_or(text)
        .replace("\r\n", "\n");
    let rest = normalized
        .strip_prefix("---\n")
        .context("role must begin with YAML frontmatter")?;
    let end = rest
        .find("\n---")
        .context("unterminated YAML frontmatter")?;
    let frontmatter = &rest[..end];
    let prompt = rest[end + 4..].trim().to_owned();
    if prompt.is_empty() {
        anyhow::bail!("missing role prompt in Markdown body");
    }
    let parsed: RoleFrontmatter =
        serde_yaml::from_str(frontmatter).context("parsing YAML frontmatter")?;
    if parsed
        .extra
        .keys()
        .any(|key| key != "opencode" && key != "model" && key != "tools")
    {
        anyhow::bail!(
            "unsupported role frontmatter fields: {}",
            parsed.extra.keys().cloned().collect::<Vec<_>>().join(", ")
        );
    }
    let mut opencode = match parsed.extra.get("opencode") {
        None => BTreeMap::new(),
        Some(serde_yaml::Value::Mapping(values)) => values
            .iter()
            .map(|(key, value)| {
                let key = key
                    .as_str()
                    .context("OpenCode override keys must be strings")?
                    .to_owned();
                Ok((key, value.clone()))
            })
            .collect::<Result<BTreeMap<_, _>>>()?,
        Some(_) => anyhow::bail!("`opencode` overrides must be a mapping"),
    };
    for key in ["model", "tools"] {
        if !opencode.contains_key(key) {
            if let Some(value) = parsed.extra.get(key) {
                opencode.insert(key.to_owned(), value.clone());
            }
        }
    }
    if matches!(opencode.get("tools"), Some(serde_yaml::Value::Sequence(_)))
        && opencode.contains_key("permission")
    {
        anyhow::bail!(
            "Claude-style role `tools` allowlists cannot be combined with OpenCode `permission` overrides"
        );
    }
    if let Some(tools) = opencode.get_mut("tools") {
        normalize_tools(tools)?;
    }
    // OpenCode's optional `tools` accepts an object or absence, not an explicit null.
    if opencode
        .get("tools")
        .is_some_and(serde_yaml::Value::is_null)
    {
        opencode.remove("tools");
    }
    let opencode = opencode;
    if parsed.name.is_empty()
        || parsed
            .name
            .chars()
            .any(|c| !(c.is_ascii_alphanumeric() || c == '-' || c == '_'))
    {
        anyhow::bail!("role name must contain only ASCII letters, numbers, `-` or `_`");
    }
    if parsed.description.trim().is_empty() {
        anyhow::bail!("role description must not be empty");
    }
    let opencode = if opencode.is_empty() {
        None
    } else {
        Some(serde_yaml::to_string(&opencode)?.trim().to_owned())
    };
    let role = Role {
        name: parsed.name,
        description: parsed.description,
        prompt,
        opencode,
    };
    Ok((role, normalized))
}

/// Render the OpenCode user-agent Markdown format using the observed discovery convention.
pub fn render_opencode_role(role: &Role, prefix: &str) -> (String, String) {
    let name = format!("{prefix}{}", role.name);
    let mut content = format!("---\ndescription: {}\n", yaml_quote(&role.description));
    if let Some(overrides) = &role.opencode {
        content.push_str(overrides);
        content.push('\n');
    }
    content.push_str("mode: subagent\n---\n");
    content.push_str(&role.prompt);
    content.push('\n');
    (name, content)
}

fn yaml_quote(value: &str) -> String {
    serde_yaml::to_string(value)
        .unwrap_or_else(|_| format!("\"{}\"", value.replace('"', "\\\"")))
        .trim()
        .to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn discover_roles_ignores_readme_markdown_without_role_frontmatter() {
        let temp = tempfile::tempdir().unwrap();
        std::fs::write(
            temp.path().join("README.md"),
            "# Role-card directory\n\nThis file documents canonical roles.\n",
        )
        .unwrap();
        std::fs::write(
            temp.path().join("sample.md"),
            "---\nname: sample\ndescription: A neutral role.\n---\nSummarize carefully.\n",
        )
        .unwrap();

        let roles = discover_roles(temp.path()).unwrap();

        assert_eq!(roles.len(), 1);
        assert_eq!(roles[0].name, "sample");
    }

    #[test]
    fn discovers_roles_and_renders_opencode_agent_markdown() {
        let temp = tempfile::tempdir().unwrap();
        std::fs::write(
            temp.path().join("sample.md"),
            "---\nname: sample\ndescription: A neutral role.\n---\nSummarize carefully.\n",
        )
        .unwrap();
        let roles = discover_roles(temp.path()).unwrap();
        assert_eq!(roles.len(), 1);
        assert_eq!(roles[0].prompt, "Summarize carefully.");
        assert_eq!(render_opencode_role(&roles[0], "ex-").0, "ex-sample");
    }

    #[test]
    fn legacy_fields_are_not_rendered_and_unknown_fields_are_rejected() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("role.md");
        std::fs::write(
            &path,
            "---\nname: sample\ndescription: A neutral role.\nmodel: legacy-model\ntools: [Read]\n---\nPrompt text.\n",
        )
        .unwrap();
        let roles = discover_roles(temp.path()).unwrap();
        let rendered = render_opencode_role(&roles[0], "ex-").1;
        assert!(rendered.contains("model: legacy-model"));
        let frontmatter: serde_yaml::Value = serde_yaml::from_str(
            rendered
                .strip_prefix("---\n")
                .unwrap()
                .split("\n---\n")
                .next()
                .unwrap(),
        )
        .unwrap();
        let tools = frontmatter.get("tools").unwrap().as_mapping().unwrap();
        assert_eq!(tools.len(), 2);
        assert_eq!(
            tools.get("*").and_then(serde_yaml::Value::as_bool),
            Some(false)
        );
        assert_eq!(
            tools.get("read").and_then(serde_yaml::Value::as_bool),
            Some(true)
        );

        std::fs::write(
            &path,
            "---\nname: sample\ndescription: A neutral role.\nopencode:\n  temperature: 0.2\n---\nPrompt text.\n",
        )
        .unwrap();
        let roles = discover_roles(temp.path()).unwrap();
        let rendered = render_opencode_role(&roles[0], "ex-").1;
        assert!(rendered.contains("temperature: 0.2"));

        std::fs::write(
            &path,
            "---\nname: sample\ndescription: A neutral role.\nopencode:\n  temperature: 0.2\n---\nPrompt text.\n",
        )
        .unwrap();
        let roles = discover_roles(temp.path()).unwrap();
        let rendered = render_opencode_role(&roles[0], "ex-").1;
        assert!(!rendered.contains("legacy-only"));
        assert!(!rendered.contains("Read"));

        std::fs::write(
            &path,
            "---\nname: sample\ndescription: A neutral role.\nopencode:\n  temperature: 0.2\n---\nPrompt text.\n",
        )
        .unwrap();
        let roles = discover_roles(temp.path()).unwrap();
        let rendered = render_opencode_role(&roles[0], "ex-").1;
        assert!(rendered.contains("temperature: 0.2"));

        std::fs::write(
            &path,
            "---\nname: sample\ndescription: A neutral role.\nopencode: invalid\n---\nPrompt text.\n",
        )
        .unwrap();
        let err = discover_roles(temp.path()).unwrap_err();
        assert!(format!("{err:#}").contains("overrides must be a mapping"));

        std::fs::write(
            &path,
            "---\nname: sample\ndescription: A neutral role.\nunsupported: value\n---\nPrompt text.\n",
        )
        .unwrap();
        let err = discover_roles(temp.path()).unwrap_err();
        assert!(format!("{err:#}").contains("unsupported role frontmatter fields"));

        std::fs::write(
            &path,
            "---\nname: sample\ndescription: A neutral role.\n---\n",
        )
        .unwrap();
        let err = discover_roles(temp.path()).unwrap_err();
        assert!(format!("{err:#}").contains("missing role prompt"));
    }

    /// Deterministic contract for OpenCode v1.19.6: `ConfigAgentV1.normalize` turns tool booleans
    /// into permission rules, custom agents start with `*` allowed, and `Permission.evaluate`
    /// applies the last rule matching the permission through `Wildcard.match`. These semantics
    /// come from commit f4e363c8295fa90a03dddc451882fffe8fbce357 (`packages/core/src/v1/config/agent.ts`,
    /// `packages/opencode/src/agent/agent.ts`, `packages/opencode/src/permission/index.ts`, and
    /// `packages/core/src/util/wildcard.ts`).
    fn pinned_v1_19_6_effective_permission(
        tools: &serde_yaml::Mapping,
        tool: &str,
        preceding_rules: &[(&str, bool)],
    ) -> &'static str {
        let mut rules = vec![("*", true)]; // custom-agent default permission
        rules.extend_from_slice(preceding_rules);
        for (key, value) in tools {
            let name = key.as_str().expect("tool keys are strings");
            let permission = if matches!(name, "write" | "edit" | "patch") {
                "edit"
            } else {
                name
            };
            rules.push((
                permission,
                value.as_bool().expect("tool values are booleans"),
            ));
        }
        rules
            .into_iter()
            .rev()
            .find(|(permission, _)| *permission == "*" || *permission == tool)
            .map(|(_, allowed)| if allowed { "allow" } else { "deny" })
            .unwrap_or("ask")
    }

    fn rendered_tools(path: &Path, text: &str) -> serde_yaml::Value {
        std::fs::write(path, text).unwrap();
        let roles = discover_roles(path.parent().unwrap()).unwrap();
        let rendered = render_opencode_role(&roles[0], "ex-").1;
        serde_yaml::from_str(
            rendered
                .strip_prefix("---\n")
                .unwrap()
                .split("\n---\n")
                .next()
                .unwrap(),
        )
        .unwrap()
    }

    #[test]
    fn legacy_tool_lists_keep_allowlist_semantics_and_native_maps_stay_exact() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("role.md");
        let frontmatter = rendered_tools(
            &path,
            "---\nname: reviewer\ndescription: Review.\ntools: [Read, Grep, Glob]\n---\nReview carefully.\n",
        );
        let tools = frontmatter.get("tools").unwrap().as_mapping().unwrap();
        assert_eq!(
            tools.get("*").and_then(serde_yaml::Value::as_bool),
            Some(false)
        );
        for tool in ["read", "grep", "glob"] {
            assert_eq!(
                tools.get(tool).and_then(serde_yaml::Value::as_bool),
                Some(true)
            );
            assert_eq!(
                pinned_v1_19_6_effective_permission(tools, tool, &[("read", false)]),
                "allow",
                "role allow overrides an earlier user denial for {tool}"
            );
        }
        for tool in ["bash", "edit", "write", "task", "mcp_custom"] {
            assert_eq!(
                pinned_v1_19_6_effective_permission(tools, tool, &[]),
                "deny",
                "unlisted tool {tool} is denied despite the global allow"
            );
        }

        let frontmatter = rendered_tools(
            &path,
            "---\nname: reviewer\ndescription: Review.\ntools: [' Read ']\n---\nReview carefully.\n",
        );
        let tools = frontmatter.get("tools").unwrap().as_mapping().unwrap();
        assert_eq!(
            tools.get("read").and_then(serde_yaml::Value::as_bool),
            Some(true)
        );
        let frontmatter = rendered_tools(
            &path,
            "---\nname: reviewer\ndescription: Review.\ntools: []\n---\nReview carefully.\n",
        );
        let tools = frontmatter.get("tools").unwrap().as_mapping().unwrap();
        assert_eq!(tools.len(), 1);
        assert_eq!(
            pinned_v1_19_6_effective_permission(tools, "read", &[]),
            "deny"
        );

        for (list, expected_error) in [
            ("['   ']", "entries must not be empty"),
            ("[Read, ' read ']", "collide after OpenCode name mapping"),
            ("[Bash]", "unknown Claude-style role tool"),
            ("[Custom_MCP]", "unknown Claude-style role tool"),
            ("[Read, 7]", "entries must be strings"),
        ] {
            let text = format!(
                "---\nname: reviewer\ndescription: Review.\ntools: {list}\n---\nReview carefully.\n"
            );
            std::fs::write(&path, text).unwrap();
            let err = discover_roles(temp.path()).unwrap_err();
            assert!(format!("{err:#}").contains(expected_error), "{err:#}");
        }
        std::fs::write(
            &path,
            "---\nname: reviewer\ndescription: Review.\ntools: [Read]\nopencode:\n  permission:\n    bash: allow\n---\nReview carefully.\n",
        )
        .unwrap();
        assert!(format!("{:#}", discover_roles(temp.path()).unwrap_err())
            .contains("cannot be combined with OpenCode `permission` overrides"));

        // Native OpenCode maps are exact overlays, including custom case and booleans.
        let frontmatter = rendered_tools(
            &path,
            "---\nname: reviewer\ndescription: Review.\nopencode:\n  tools:\n    read: false\n    MCP_CustomCase: true\n    explicitDeny: false\n---\nReview carefully.\n",
        );
        let tools = frontmatter.get("tools").unwrap().as_mapping().unwrap();
        assert_eq!(tools.len(), 3);
        assert_eq!(
            tools.get("read").and_then(serde_yaml::Value::as_bool),
            Some(false)
        );
        assert_eq!(
            tools
                .get("MCP_CustomCase")
                .and_then(serde_yaml::Value::as_bool),
            Some(true)
        );
        assert_eq!(
            tools
                .get("explicitDeny")
                .and_then(serde_yaml::Value::as_bool),
            Some(false)
        );
        assert!(!tools.contains_key("*"));
        assert_eq!(
            pinned_v1_19_6_effective_permission(tools, "read", &[]),
            "deny"
        );
        assert_eq!(
            pinned_v1_19_6_effective_permission(tools, "MCP_CustomCase", &[]),
            "allow"
        );
        assert_eq!(
            pinned_v1_19_6_effective_permission(
                tools,
                "mcp_customcase",
                &[("mcp_customcase", false)]
            ),
            "deny",
            "an exact native key must not be rewritten to another case"
        );
        assert_eq!(
            pinned_v1_19_6_effective_permission(tools, "explicitDeny", &[]),
            "deny"
        );

        let frontmatter = rendered_tools(
            &path,
            "---\nname: reviewer\ndescription: Review.\nopencode:\n  tools:\n    '*': false\n    MCP_CustomCase: true\n---\nReview carefully.\n",
        );
        let tools = frontmatter.get("tools").unwrap().as_mapping().unwrap();
        assert_eq!(
            pinned_v1_19_6_effective_permission(tools, "MCP_CustomCase", &[]),
            "allow"
        );
        assert_eq!(
            pinned_v1_19_6_effective_permission(tools, "mcp_customcase", &[]),
            "deny"
        );
        assert_eq!(
            pinned_v1_19_6_effective_permission(tools, "bash", &[]),
            "deny"
        );

        std::fs::write(
            &path,
            "---\nname: reviewer\ndescription: Review.\nopencode:\n  tools:\n    read: enabled\n---\nReview carefully.\n",
        )
        .unwrap();
        assert!(format!("{:#}", discover_roles(temp.path()).unwrap_err())
            .contains("role `tools` values must be booleans"));
        let frontmatter = rendered_tools(
            &path,
            "---\nname: reviewer\ndescription: Review.\ntools:\n---\nReview carefully.\n",
        );
        assert!(frontmatter.get("tools").is_none());
    }

    #[test]
    fn profile_selection_includes_only_matching_or_shared_repositories() {
        let config = ah_core::AgentHomeConfig::from_path(
            &Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../tests/fixtures/shared-home/agent-home.toml"),
        )
        .unwrap();
        let selected = ProfileSelection::from_config(&config, Profile::Core);
        assert!(selected.repositories.is_empty());
        // An empty `profiles` list means developer and lead; core never has repositories.
        let mut shared = config.clone();
        shared.repos[0].profiles.clear();
        assert!(ProfileSelection::from_config(&shared, Profile::Core)
            .repositories
            .is_empty());
        for profile in [Profile::Developer, Profile::Lead] {
            assert_eq!(
                ProfileSelection::from_config(&shared, profile)
                    .repositories
                    .len(),
                1
            );
        }
        let developer = ProfileSelection::from_config(&config, Profile::Developer);
        assert_eq!(
            developer
                .repositories
                .iter()
                .map(|repo| repo.name.as_str())
                .collect::<Vec<_>>(),
            vec!["sample-app"]
        );
        assert!(ProfileSelection::from_name(&config, "unrecognized").is_err());
    }

    #[test]
    fn discovers_skill_directories_deterministically_and_ignores_non_skills() {
        let root = tempfile::tempdir().unwrap();
        let skills = root.path().join("Agents/Skills");
        std::fs::create_dir_all(skills.join("zeta")).unwrap();
        std::fs::create_dir_all(skills.join("alpha")).unwrap();
        std::fs::create_dir_all(skills.join("notes-only")).unwrap();
        std::fs::write(skills.join("zeta/SKILL.md"), "z").unwrap();
        std::fs::write(skills.join("alpha/SKILL.md"), "a").unwrap();
        std::fs::write(skills.join("notes-only/README.md"), "ignore").unwrap();

        let found = discover_skills(&skills).unwrap();
        assert_eq!(
            found
                .iter()
                .map(|skill| skill.name.as_str())
                .collect::<Vec<_>>(),
            ["alpha", "zeta"]
        );
        assert_eq!(found[0].source, skills.join("alpha"));
    }
}

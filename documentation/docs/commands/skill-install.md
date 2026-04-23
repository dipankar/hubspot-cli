# `hubspot skill-install`

Install Claude Code skills that teach an AI agent how to drive the `hubspot` CLI. One skill is written per CRM object so Claude auto-loads only the relevant skill for a given task (contacts, companies, deals, tickets, products, quotes, line items, custom objects).

Each skill is a `SKILL.md` file with YAML frontmatter. Claude Code's skill router indexes the `description` field and loads the file on demand, so installing all eight does **not** inflate Claude's context for every prompt.

## Usage

```
hubspot skill-install [--user | --project] [--dir <path>]
                      [--only <skill>[,<skill>...]] [--force]
                      [--dry-run]
```

## Options

| Flag | Description |
| --- | --- |
| `--user` | Install into the user-level directory (default). Resolves to `~/.claude/skills/`. |
| `--project` | Install into `./.claude/skills/` in the current working directory — versioned with the repo. |
| `--dir <path>` | Explicit target directory; overrides `--user` / `--project`. |
| `--only <list>` | Comma-separated subset: `contacts,companies,deals,tickets,products,quotes,line-items,custom-objects`. |
| `--force` | Overwrite existing `SKILL.md` files. Without `--force`, existing files are preserved and reported as `skipped-exists`. |
| `--dry-run` | Print the action plan as JSON without writing anything. |

All global options (`--output`, `--quiet`, etc.) apply.

## What gets installed

```
<target>/
├── hubspot-contacts/SKILL.md
├── hubspot-companies/SKILL.md
├── hubspot-deals/SKILL.md
├── hubspot-tickets/SKILL.md
├── hubspot-products/SKILL.md
├── hubspot-quotes/SKILL.md
├── hubspot-line-items/SKILL.md
└── hubspot-custom-objects/SKILL.md
```

Every `SKILL.md` includes:

- A Claude-facing `description` tuned to match natural language ("HubSpot contact", "deal in HubSpot") so the skill router triggers reliably.
- Auth prerequisites (`HUBSPOT_ACCESS_TOKEN`, profile selection).
- The canonical command patterns the agent should reach for.
- Filter-group operator reference and pagination idioms.
- Error codes and their exit codes.
- Required scopes.

## Output shape

```json
{
  "success": true,
  "data": {
    "target": "/home/alice/.claude/skills",
    "scope": "user",
    "dry_run": false,
    "actions": [
      { "skill": "hubspot-contacts", "path": "…/SKILL.md", "status": "written" },
      { "skill": "hubspot-deals",    "path": "…/SKILL.md", "status": "skipped-exists" }
    ]
  }
}
```

`status` values: `written`, `overwritten`, `skipped-exists`, `would-write`, `would-overwrite`, `would-skip` (the `would-*` variants only appear with `--dry-run`).

## Examples

```bash
# First install, user-level
hubspot skill-install

# Ship skills with a project so the whole team picks them up
hubspot skill-install --project

# Re-install after upgrading the CLI (updates wording in SKILL.md)
hubspot skill-install --force

# Scaffold only contact + deal skills
hubspot skill-install --only contacts,deals

# Inspect before writing
hubspot skill-install --dry-run --output json-pretty
```

## Troubleshooting

- **"could not resolve home directory"** — pass `--dir` explicitly, or set `HOME`.
- **Claude Code doesn't pick up the skill** — confirm you installed to `~/.claude/skills/` (user) or the project's `./.claude/skills/` (project). Restart Claude Code after install.
- **You want to customize the skill content** — the generated `SKILL.md` is ordinary markdown. Edit it; `skill-install` without `--force` will leave your changes alone on re-run.

## See also

- [`hubspot mcp`](mcp.md) — sibling integration exposing the CLI over the Model Context Protocol
- [LLM Integration → Skills](../llm-integration/skills.md) — deeper dive into how skills are authored

# Claude Code Skills

`hubspot skill-install` drops a curated set of Claude Code skills into a skills directory so Claude auto-discovers the CLI without the user having to paste the README.

See the command reference: [`hubspot skill-install`](../commands/skill-install.md).

## Why one skill per object

A single monolithic "hubspot-crm" skill would load unconditionally whenever it's even mildly relevant, wasting context. Splitting by CRM object (contacts, companies, deals, tickets, products, quotes, line items, custom objects) keeps each skill laser-focused. Claude Code's skill router keys on the `description` field, so only the skill that matches the current prompt gets loaded.

## Anatomy of a SKILL.md

Every generated file follows the same structure:

```
---
name: hubspot-<object>
description: Use when the user wants to … via the `hubspot` command-line tool.
---

# HubSpot <Object> (via `hubspot` CLI)

- Auth preamble (HUBSPOT_ACCESS_TOKEN, profile selection)
- Canonical commands table (list/get/create/update/delete/search + batch)
- Filter-group operator reference
- Associating with other objects
- Output envelope reference
- Error codes and exit codes
- Required HubSpot scopes
- Tips for the agent
```

The descriptions are tuned for natural phrasing: "HubSpot contact", "deal in HubSpot", "support ticket in HubSpot", and so on, so the router triggers on what users actually say.

## User-level vs project-level

| Mode | Location | When to prefer |
| --- | --- | --- |
| `--user` (default) | `~/.claude/skills/` | You use `hubspot-cli` across many projects. One install serves them all. |
| `--project` | `./.claude/skills/` | Per-project customisations, or you want every collaborator who checks out the repo to get the skills via git. |
| `--dir <path>` | explicit | CI jobs, containerised Claude setups, or sharing skills out-of-band. |

You can run both — Claude merges skills from every configured skills root.

## Updating skills

Re-run `hubspot skill-install --force` after upgrading the CLI. The `SKILL.md` templates are embedded in the binary with `include_str!`, so each release ships the latest prose. Hand-edited files are preserved unless `--force` is passed.

## Customising skills

The generated files are plain markdown. Edit in place to:

- Pin property-name conventions specific to your portal.
- Remove commands your users shouldn't run (e.g. redact `delete`).
- Add in-house filter-group snippets.

Your edits survive `hubspot skill-install` runs that omit `--force`.

## Distribution without installing

If you want to hand out the skills without asking users to install the CLI first, the release workflow is set up to attach a `hubspot-skills-vX.Y.Z.zip` archive to each [GitHub release](https://github.com/dipankar/hubspot-cli/releases) (none published yet). Until then, copy `assets/skills/` from the repository. The archive contains the same eight skill directories that `skill-install` writes.

## Verifying a clean install

```bash
hubspot skill-install --dry-run --output json | jq '.data.actions | length'
# 8

ls ~/.claude/skills | grep hubspot
# hubspot-companies
# hubspot-contacts
# hubspot-custom-objects
# hubspot-deals
# hubspot-line-items
# hubspot-products
# hubspot-quotes
# hubspot-tickets
```

## Related

- [MCP server](mcp.md) — if your agent speaks MCP, prefer that over CLI skills.
- [Agent patterns](agent-patterns.md) — the pattern library the skills implement.

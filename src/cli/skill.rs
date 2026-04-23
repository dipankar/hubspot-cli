//! `hubspot skill-install` subcommand.
//!
//! Installs Claude Code-compatible skill files that teach an AI agent how to
//! drive the hubspot CLI. One skill is written per CRM object so Claude can
//! auto-load only the relevant skill for a given task.

use clap::{Args, ValueEnum};

/// Install Claude Code skills for the HubSpot CLI.
///
/// Writes one skill per CRM object (contacts, companies, deals, tickets,
/// products, quotes, line items, custom objects) into a Claude Code skills
/// directory. After installation, Claude Code will auto-discover these skills
/// and use them when the user references HubSpot.
///
/// DEFAULT LOCATION:
///   User-level: ~/.claude/skills/ (default)
///   Project:    ./.claude/skills/ (with --project)
///   Custom:     --dir <path>
///
/// EXAMPLES:
///   # Install all 8 skills to ~/.claude/skills
///   hubspot skill-install
///
///   # Install into the current project (versioned with git)
///   hubspot skill-install --project
///
///   # Only install contact + deal skills
///   hubspot skill-install --only contacts,deals
///
///   # Preview without writing
///   hubspot skill-install --dry-run
///
///   # Overwrite existing skill files
///   hubspot skill-install --force
#[derive(Debug, Args)]
pub struct SkillInstallCommand {
    /// Install into the user-level Claude directory (default).
    ///
    /// Resolves to $XDG_CONFIG_HOME/claude/skills or ~/.claude/skills.
    #[arg(long, conflicts_with_all = ["project", "dir"])]
    pub user: bool,

    /// Install into the current project at ./.claude/skills/.
    #[arg(long, conflicts_with_all = ["user", "dir"])]
    pub project: bool,

    /// Explicit target directory (wins over --user / --project).
    #[arg(long, value_name = "PATH")]
    pub dir: Option<String>,

    /// Only install a subset of skills (comma-separated).
    ///
    /// Valid values: contacts, companies, deals, tickets, products, quotes,
    /// line-items, custom-objects.
    #[arg(long, value_delimiter = ',', value_name = "SKILL")]
    pub only: Option<Vec<SkillName>>,

    /// Overwrite existing SKILL.md files.
    #[arg(long)]
    pub force: bool,
}

/// Names of the installable skills. Matches directories under assets/skills/.
#[derive(Debug, Clone, Copy, ValueEnum, PartialEq, Eq)]
#[value(rename_all = "kebab-case")]
pub enum SkillName {
    Contacts,
    Companies,
    Deals,
    Tickets,
    Products,
    Quotes,
    LineItems,
    CustomObjects,
}

impl SkillName {
    pub const ALL: &'static [SkillName] = &[
        SkillName::Contacts,
        SkillName::Companies,
        SkillName::Deals,
        SkillName::Tickets,
        SkillName::Products,
        SkillName::Quotes,
        SkillName::LineItems,
        SkillName::CustomObjects,
    ];

    /// Directory name under the skills root (e.g. `hubspot-contacts`).
    pub fn dir_name(self) -> &'static str {
        match self {
            SkillName::Contacts => "hubspot-contacts",
            SkillName::Companies => "hubspot-companies",
            SkillName::Deals => "hubspot-deals",
            SkillName::Tickets => "hubspot-tickets",
            SkillName::Products => "hubspot-products",
            SkillName::Quotes => "hubspot-quotes",
            SkillName::LineItems => "hubspot-line-items",
            SkillName::CustomObjects => "hubspot-custom-objects",
        }
    }

    /// Static SKILL.md body baked into the binary.
    pub fn body(self) -> &'static str {
        match self {
            SkillName::Contacts => include_str!("../../assets/skills/hubspot-contacts/SKILL.md"),
            SkillName::Companies => {
                include_str!("../../assets/skills/hubspot-companies/SKILL.md")
            }
            SkillName::Deals => include_str!("../../assets/skills/hubspot-deals/SKILL.md"),
            SkillName::Tickets => include_str!("../../assets/skills/hubspot-tickets/SKILL.md"),
            SkillName::Products => include_str!("../../assets/skills/hubspot-products/SKILL.md"),
            SkillName::Quotes => include_str!("../../assets/skills/hubspot-quotes/SKILL.md"),
            SkillName::LineItems => {
                include_str!("../../assets/skills/hubspot-line-items/SKILL.md")
            }
            SkillName::CustomObjects => {
                include_str!("../../assets/skills/hubspot-custom-objects/SKILL.md")
            }
        }
    }
}

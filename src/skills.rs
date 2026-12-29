use anyhow::{Context, Result, ensure};
use std::{fs, io::Write, path::PathBuf};

const SKILLS: &[(&str, &str)] = &[
    ("ipto-match", include_str!("../skills/ipto-match/SKILL.md")),
    (
        "ipto-listing",
        include_str!("../skills/ipto-listing/SKILL.md"),
    ),
    (
        "ipto-response",
        include_str!("../skills/ipto-response/SKILL.md"),
    ),
];

#[derive(clap::Args)]
pub struct Skills {
    #[command(subcommand)]
    action: Action,
}

#[derive(clap::Subcommand)]
enum Action {
    /// List the embedded skill names.
    List,
    /// Print one SKILL.md for review.
    Show { name: String },
    /// Install one skill into a new subdirectory of the supplied skills root.
    Install {
        name: String,
        #[arg(long)]
        dir: PathBuf,
    },
}

fn lookup(name: &str) -> Result<&'static str> {
    SKILLS
        .iter()
        .find(|(key, _)| *key == name)
        .map(|(_, body)| *body)
        .context("Unknown skill. Run ipto-network skills list.")
}

impl Skills {
    pub fn run(self) -> Result<()> {
        match self.action {
            Action::List => {
                for (name, _) in SKILLS {
                    println!("{name}");
                }
            }
            Action::Show { name } => print!("{}", lookup(&name)?),
            Action::Install { name, dir } => {
                let body = lookup(&name)?;
                ensure!(!dir.as_os_str().is_empty(), "Choose a skills directory");
                fs::create_dir_all(&dir)?;
                let target = dir.join(name);
                fs::create_dir(&target)
                    .context("Choose a new skill directory. Existing skills are never replaced.")?;
                let path = target.join("SKILL.md");
                fs::File::create_new(&path)?.write_all(body.as_bytes())?;
                println!("Installed {}", path.display());
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_names_only() {
        assert!(lookup("../ipto-match").is_err());
        for (name, text) in SKILLS {
            assert!(text.starts_with(&format!("---\nname: {name}\ndescription:")));
        }
    }
}

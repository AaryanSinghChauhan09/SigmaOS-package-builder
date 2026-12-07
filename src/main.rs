use chrono::Utc;
use sigmaos_package_builder::{BuildEntry, BuildEnv, PackageBuilder, PackageFormat, Recipe};
use std::path::PathBuf;
use std::process;

fn state_path() -> PathBuf {
    dirs::state_dir()
        .map(|p| p.join("sigmaos/package-builder.json"))
        .unwrap_or_else(|| PathBuf::from("/var/lib/sigmaos/package-builder.json"))
}

fn parse_format(s: &str) -> PackageFormat {
    match s {
        "deb" => PackageFormat::Deb,
        "rpm" => PackageFormat::Rpm,
        "arch" => PackageFormat::Arch,
        "tar" => PackageFormat::Tar,
        "zip" => PackageFormat::Zip,
        _ => PackageFormat::Tar,
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: {} <command> [args]", args[0]);
        eprintln!("Commands: add-recipe, remove-recipe, list-recipes, add-env, remove-env, list-envs, record-build, history, path");
        process::exit(1);
    }

    let mut builder = PackageBuilder::new(state_path())?;

    match args[1].as_str() {
        "add-recipe" => {
            if args.len() < 9 {
                eprintln!("Usage: {} add-recipe <id> <name> <version> <format> <source> <script> <output> <env>", args[0]);
                process::exit(1);
            }
            let recipe = Recipe {
                id: args[2].clone(),
                name: args[3].clone(),
                version: args[4].clone(),
                format: parse_format(&args[5]),
                source_url: args[6].clone(),
                build_script: PathBuf::from(&args[7]),
                output_dir: PathBuf::from(&args[8]),
                build_env_id: args[9].clone(),
            };
            builder.add_recipe(recipe);
            builder.save()?;
            println!("Recipe added");
        }
        "remove-recipe" => {
            if args.len() < 3 {
                eprintln!("Usage: {} remove-recipe <id>", args[0]);
                process::exit(1);
            }
            builder.remove_recipe(&args[2])?;
            builder.save()?;
            println!("Recipe removed");
        }
        "list-recipes" => {
            for r in builder.recipes.values() {
                println!("{} {} - {:?} - {}", r.id, r.name, r.format, r.version);
            }
        }
        "add-env" => {
            if args.len() < 6 {
                eprintln!("Usage: {} add-env <id> <name> <base> <path>", args[0]);
                process::exit(1);
            }
            let env = BuildEnv {
                id: args[2].clone(),
                name: args[3].clone(),
                base_image: args[4].clone(),
                path: PathBuf::from(&args[5]),
                enabled: true,
            };
            builder.add_build_env(env);
            builder.save()?;
            println!("Build environment added");
        }
        "remove-env" => {
            if args.len() < 3 {
                eprintln!("Usage: {} remove-env <id>", args[0]);
                process::exit(1);
            }
            builder.build_envs.remove(&args[2]);
            builder.save()?;
            println!("Build environment removed");
        }
        "list-envs" => {
            for e in builder.build_envs.values() {
                println!(
                    "{} {} - {} - enabled: {}",
                    e.id, e.name, e.base_image, e.enabled
                );
            }
        }
        "record-build" => {
            if args.len() < 4 {
                eprintln!(
                    "Usage: {} record-build <recipe> [success] [output]",
                    args[0]
                );
                process::exit(1);
            }
            let success = args.get(3).map(|s| s == "true").unwrap_or(true);
            let output = args.get(4).map(|s| PathBuf::from(s));
            builder.record_build(BuildEntry {
                id: format!("build-{}", Utc::now().timestamp()),
                recipe_id: args[2].clone(),
                started_at: Utc::now(),
                completed_at: Some(Utc::now()),
                success,
                output_path: output,
                error: None,
            });
            builder.save()?;
            println!("Build recorded");
        }
        "history" => {
            println!("Build history:");
            for e in &builder.history {
                println!("  {} - {} - success: {}", e.id, e.recipe_id, e.success);
            }
        }
        "path" => println!("{}", state_path().display()),
        _ => {
            eprintln!("Unknown command: {}", args[1]);
            process::exit(1);
        }
    }
    Ok(())
}

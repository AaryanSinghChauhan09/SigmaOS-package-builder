# SigmaOS-package-builder

Package building and bundling for SigmaOS.

## Features

- **Package Formats**: DEB, RPM, Arch (pkg.tar.zst), TAR, ZIP
- **Package Recipes**: Define package sources, build scripts, and outputs
- **Build Environments**: Chroot/container-based build environments
- **Build History**: Track package build results with timestamps
- **JSON Persistence**: `$XDG_STATE_HOME/sigmaos/package-builder.json`

## CLI

```
sigmaos-package-builder add-recipe <id> <name> <version> <format> <source> <script> <output> <env>
sigmaos-package-builder remove-recipe <id>
sigmaos-package-builder list-recipes
sigmaos-package-builder add-env <id> <name> <base> <path>
sigmaos-package-builder remove-env <id>
sigmaos-package-builder list-envs
sigmaos-package-builder record-build <recipe> [success] [output]
sigmaos-package-builder history
sigmaos-package-builder path
```

## What's next

- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

- [SigmaOS-pkg-core](https://github.com/AaryanSinghChauhan09/SigmaOS-pkg-core) — Package format core — name/version validation, dependency parsing, version-constraint matching
- [SigmaOS-pacman](https://github.com/AaryanSinghChauhan09/SigmaOS-pacman) — Universal Pacman wrapper for SigmaOS. Delegates to the system's pacman while tracking installs in the SigmaOS solver DB. Supports install, remove, and search actions. Generates /etc/pacman.d/sigmaos.conf with core/extra mirrors if needed.
- [SigmaOS-apt](https://github.com/AaryanSinghChauhan09/SigmaOS-apt) — SigmaOS package-management API for APT operations, package metadata, local package inspection, and classic plus deb822 source configuration parsing.

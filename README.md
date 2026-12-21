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

## See Also

- [SigmaOS-pkg-mgr](https://github.com/AaryanSinghChauhan09/SigmaOS-pkg-core)
- [SigmaOS-pacman](https://github.com/AaryanSinghChauhan09/SigmaOS-pacman)
- [SigmaOS-apt](https://github.com/AaryanSinghChauhan09/SigmaOS-apt)

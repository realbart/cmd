# Major step 9: memory, packaging and compatibility

Minimize memory with a shared execution host where safe, small
native clients and on-demand utilities. Measure the complete process tree
rather than assuming runtime code pages or loaded assemblies behave a
particular way.

## Testable steps

- [Measure memory and startup](01-memory-measurement.md)
- [Load and unload utility modules](02-module-unloading.md)
- [Package launchers and runtime](03-packaging.md)
- [Reference-based compatibility](04-reference-testing.md)
- [Release compatibility report](05-compatibility-report.md)
- [Platform installation layout](07-installation-layout.md)

The [native/CIL/JVM comparison](06-native-versus-cil.md) is historical
research; Rust has been selected and no language comparison is required.

# Major step 6: virtual paths and environment

Implement mappings, DOS-style path resolution and a per-invocation environment
derived from the calling process. System
configuration supplies defaults that users may override. Mapping is an
application-level view, not automatic native-program virtualization.

## Testable steps

- [Initialize and update mappings](01-mapping-initialization.md)
- [Cross-session mapping consistency](02-shared-mapping-consistency.md)
- [Virtual path resolution](03-virtual-path-resolution.md)
- [Filesystem compatibility](04-filesystem-compatibility.md)
- [Import and translate the environment](05-environment-import.md)
- [Native process boundary](06-native-process-boundary.md)
- [Mapping security and identity](07-mapping-security.md)
- [Linux hidden attributes](08-linux-hidden-attributes.md)
- [Windows 11: names with forbidden characters](09-windows-11-forbidden-names.md)

# DOS command files and host invocation

**Result:** Provide real `.exe`/`.com` files for product-supplied external
commands. The host invokes them through `bat -c ...` or the explicit product
`cmd` launcher; the product resolves and loads the corresponding file.
On Unix install those DOS command files without execute permissions.
An optional protective prefix or extension mechanism may support direct host
execution, but it is not the normal path or a requirement. See
[native modules](11-native-prefixed-modules.md).

**Acceptance:** Invoke the same utility through the host's `bat` launcher
and from within BAT with spaces, quotes, empty args, redirected binary I/O
and nonzero exit. Verify real on-disk entries, absent Unix execute bits,
missing/deleted files, missing daemon and missing modules. No utility call
requires another daemon or a duplicate full filesystem implementation.

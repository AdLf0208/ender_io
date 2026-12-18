# Package receipt - enderio 0.2.19

| field | value |
|---|---|
| version | `0.2.19` |
| file | `enderio.hmod` |
| bytes | 143,321 |
| sha256 | `498f6d498935b197b6c155e9430eee7b0d1580c69954eb1747d39cec8cc56528` |
| source | this tag - the tree here is the source that produced the archive |
| game | 26.3 |
| horizon | `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` |
| horizon-mixins | `e59da9094f0c2fdda6c627fe9eff22dec6a906f0` |

## Verification of these exact bytes

The hosted workflow built the package twice (`BUILD_CMP=identical`, both
builds sha256 `498f6d49…`); `cargo horizon-mod check enderio.hmod` exits 0
with this digest; `cargo horizon-mod fits enderio.hmod --build 7ec3f5b`
prints `7ec3f5b  made for`. The hosted slice run that proved the same source
in game is recorded in `notes.md` (run 50208733135: ladder 98 passed, e2e
PASS + `EXIT:0`, inverted SELFTEST `EXIT:1` naming the bundle assertion).

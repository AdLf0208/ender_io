# Package receipt - enderio 0.2.18

| field | value |
|---|---|
| version | `0.2.18` |
| file | `enderio.hmod` |
| bytes | 137,540 |
| sha256 | `0121da682657cc0cfca756c5e3f1f561acbe34241f321dbe16e70db90c7cc5a0` |
| source | this tag - the tree here is the source that produced the archive |
| game | 26.3 |
| horizon | `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` |
| horizon-mixins | `e59da9094f0c2fdda6c627fe9eff22dec6a906f0` |

## Verification of these exact bytes

The hosted workflow built the package twice (`BUILD_CMP=identical`, both
builds sha256 `0121da68…`); `cargo horizon-mod check enderio.hmod` exits 0
with this digest; `cargo horizon-mod fits enderio.hmod --build 7ec3f5b`
prints `7ec3f5b  made for`. The hosted slice run that proved the same source
in game is recorded in `notes.md` (run 50135396482: ladder 90 passed, e2e
PASS + `EXIT:0`, inverted SELFTEST `EXIT:1`).

# Package receipt - enderio 0.2.14

| field | value |
|---|---|
| version | `0.2.14` |
| file | `enderio.hmod` |
| bytes | 114,650 |
| sha256 | `b8aa8fc29005648dc8adc57a23671f342748c787b779b41070ba84de8bb235f4` |
| source | this tag - the tree here is the source that produced the archive |
| game | 26.3 |
| horizon | `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` |
| horizon-mixins | `e59da9094f0c2fdda6c627fe9eff22dec6a906f0` |

## Verification of these exact bytes

Two `cargo horizon-mod build` runs produced byte-identical archives
(`cmp` clean); `cargo horizon-mod check enderio.hmod` exits 0 with this
digest; `cargo horizon-mod fits enderio.hmod --build 7ec3f5b` prints
`7ec3f5b  made for`. The hosted slice run that proved the same source in game
is recorded in `notes.md` (run 49902467003: ladder 68 passed, e2e PASS +
`EXIT:0`, inverted SELFTEST `EXIT:1`).

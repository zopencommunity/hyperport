[![Automatic version updates](https://github.com/zopencommunity/hyperport/actions/workflows/bump.yml/badge.svg)](https://github.com/ZOSOpenTools/hyperport/actions/workflows/bump.yml)

# hyper

A fast and correct HTTP implementation for Rust, for z/OS (via zopen).

hyper 1.x compiles UNMODIFIED for s390x-ibm-zos on top of the z/OS-patched
Rust foundation crates (tokio, mio, socket2, libc — see those ports).
Runtime verified: a hyper HTTP/1.1 server answering requests natively on
z/OS.

# Installation and Usage

Use the zopen package manager ([QuickStart Guide](https://zopen.community/#/Guides/QuickStart)) to install:
```bash
zopen install hyper
```

This installs the crate source under `share/rust-zos/hyper` so downstream
Rust ports (axum, reqwest, tonic) can `[patch.crates-io]` against it.

# Building from Source

1. Clone the repository:
```bash
git clone https://github.com/zopencommunity/hyperport.git
cd hyperport
```
2. Build using zopen:
```bash
zopen build -vv
```

The build cross-compiles on a LoP host with IBM's cross rustc
(s390x-ibm-zos), then links and RUNS a runtime smoke test on z/OS: a
hyper HTTP/1.1 server on 127.0.0.1:18080 answering `GET` with
`200 OK + HELLO_FROM_ZOS`.

See the [zopen porting guide](https://zopen.community/#/Guides/Porting) for more details.

# Documentation

- Patches: see [patches/README.md](patches/README.md) — hyper itself
  needs NO patches; only its tokio/mio/socket2/libc foundation carries
  z/OS fixes.

# Troubleshooting

# Contributing
Contributions are welcome! Please follow the [zopen contribution guidelines](https://github.com/zopencommunity/meta/blob/main/CONTRIBUTING.md).

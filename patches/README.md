# Patches for hyper (z/OS support)

## PR1.patch
None required — **hyper 1.6.0 compiles for s390x-ibm-zos UNMODIFIED.**

The z/OS support lives entirely in the foundation crates, already ported:
- **libc** (rust-zos-patches/libczos): z/OS socket/poll bindings. The
  poll(2) constants fix (POLLIN=0x3, POLLOUT=0x4, ...) is REQUIRED at
  runtime — without it `TcpStream::connect` hangs (poll asked for
  POLLRDBAND instead of POLLOUT).
- **mio** (rust-zos-patches/mio-zos): poll(2) selector, pipe waker
  (z/OS added to `pipe::new_raw` and `new_socket` O_NONBLOCK cfg lists).
- **socket2** (rust-zos-patches/socket2-zos6): z/OS cfg exclusions.
- **tokio** (tokioport): ucred stub + ReadDir Send workarounds.

Verified: cross-compile for s390x-ibm-zos with IBM's cross rustc, plus
**runtime validation on z/OS** — see smoke_test.sh.

## smoke_test.sh — RUNTIME validation

Builds `test/hyper_hello` on LoP, links on z/OS, and RUNS a hyper 1.x
HTTP/1.1 server on 127.0.0.1:18080. A raw TCP client issues
`GET /index.html` and the test asserts:

```
HTTP/1.1 200 OK
connection: close
content-length: 14
date: ...

HELLO_FROM_ZOS
```

Prints `SMOKE_TOTAL=1 ok` on pass; wired into buildenv `zopen_check`
(`RUST_SMOKE=0` skips). First HTTP server on z/OS powered by Rust/hyper.

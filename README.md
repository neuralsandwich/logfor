# logfor

A small utility that prefixes each line of input with an application name and writes it to a destination (by default `/dev/kmsg`). Useful for tagging output from scripts or services before forwarding it to the kernel log.

## Usage

```
logfor <APP_NAME> [OPTIONS]
```

Reads from stdin by default and writes each line prefixed with `<APP_NAME>: ` to the output.

### Options

| Flag | Description | Default |
|------|-------------|---------|
| `-i, --input <FILE>` | Read from a file instead of stdin | stdin |
| `-o, --output <FILE>` | Write to a file instead of the default | `/dev/kmsg` |

### Examples

Pipe a command's output into the kernel log:

```sh
my-service | logfor my-service
```

Prefix lines from a log file and write to a custom destination:

```sh
logfor my-app -i /var/log/my-app.log -o /tmp/tagged.log
```

## Permissions

Writing to `/dev/kmsg` requires `CAP_SYSLOG`. You can grant it to the binary after building:

```sh
sudo setcap cap_syslog+ep target/release/logfor
```

Alternatively, run the binary as root.

## Building

Requires Rust (edition 2024).

```sh
cargo build --release
```

The binary will be at `target/release/logfor`.

## Testing

```sh
cargo test
```

## License

MIT

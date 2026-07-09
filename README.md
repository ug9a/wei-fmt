# wei-fmt

`wei-fmt` is a command-line formatter for Ethereum wei amounts. It converts a base-10 wei integer into an exact ether decimal string using digit placement only; no floating-point arithmetic is involved.

## Quick start

```sh
cargo run -- 1234500000000000000
```

Output:

```text
1.2345
```

The default display scale is 18 decimal places, matching ether. Trailing fractional zeroes are removed, so integral amounts print without a decimal point.

## Flags and arguments

| Argument / flag | Value | Default | Behaviour |
| --- | --- | --- | --- |
| `<wei>` | decimal digits | required | Base-10 wei amount. Leading zeroes are accepted. |
| `--decimals N` | integer 0..36 | 18 | Display scale used when placing the decimal point. |
| `--decimals=N` | integer 0..36 | 18 | Same as the separated form. |
| `-h`, `--help` | none | none | Print usage and exit successfully. |

Exit codes:

| Code | Meaning |
| --- | --- |
| 0 | Formatting succeeded, or help was requested. |
| 2 | Invalid amount, invalid flag, or out-of-range decimal scale. |

## Examples

Format a zero amount:

```sh
cargo run -- 0
```

```text
0
```

Format at a reduced scale for a non-ether unit:

```sh
cargo run -- 1234 --decimals 2
```

```text
12.34
```

## Implementation notes

The conversion treats the wei amount as a string of decimal digits. It normalises leading zeroes, splits the digit string at the requested scale, and trims only trailing fractional zeroes. Inputs that contain signs, decimal points, whitespace, or non-digit characters are rejected rather than coerced.

The error type is a closed enum with display messages for empty input, invalid digits, malformed decimal scales, missing flag values, unknown flags, and extra positional arguments.

## Tests

```sh
cargo test
```

Unit tests cover one ether, fractional ether, leading and trailing zeroes, alternate scales, invalid digits, excessive decimal places, and command-line flag parsing.

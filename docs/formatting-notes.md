# Formatting notes

`weifmt` never parses the wei amount into a fixed-width integer. It normalises the decimal digit string, places the decimal point at the requested scale, and removes trailing fractional zeroes.

This keeps the formatter independent of host integer width and avoids floating-point rounding. The trade-off is that callers must pass a syntactically valid base-10 string; signs and separators are rejected.

When `--decimals 0` is used, the amount is treated as an integer count and no decimal point is printed.

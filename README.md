<h1 align="center">lwfinder</h1>
<p align="center" >
  <img alt="Shell" src="https://img.shields.io/badge/Shell-121011?logo=gnu-bash&logoColor=white">
  <img alt="Status" src="https://img.shields.io/badge/status-beta-yellow">
  <img alt="License" src="https://img.shields.io/badge/license-MIT-blue">
</p>

<br>

**lwfinder** is a lightweight command-line utility for fast substring search within text content with optional occurrence limiting and colored output highlighting.

## Features

- Minimal dependencies is single binary, no runtime required
- Fast pattern matching with configurable result limits
- Flexible color highlighting for matched ranges
- Simple

## Installation

### From source:

```bash
git clone git@github.com:jvmdevelop/lwfinder.git
cd lwfinder
cargo build
```

## Usage

```bash
./lwfinder -- main=<search_term> text=<content> [count=<limit>] [colors=<ranges>]
```

### Parameters

| Parameter   | Required | Description                                      |
|:------------|:--------:|:-------------------------------------------------|
| `main`      | Yes      | Search term (substring to find)                  |
| `text`      | Yes      | Input text content to search within              |
| `count`     | No       | Maximum number of matches to return (default: all) |
| `colors`    | No       | Color ranges format: `start:end:color/...`       |

### Color ranges format

```
colors=1:10:red/10:20:green
```

- `start:end:color` — highlight characters from position `start` to `end` with `color`
- multiply ranges separated by `/`
- supported colors: `red`, `green`, `blue`, `yellow`, `magenta`, `cyan`, `white`

## Examples

find all occurrences of "any" in text, limit to 10 results, highlight ranges:

```bash
./lwfinder -- main=any text=asddgdsfafdfasdasdanyasdasdhiiamkittinies count=10 colors=1:10:red/10:20:green
```

simple search without options:

```bash
./lwfinder -- main=error text="log: error in module, error handled"
```

## Output

matches are printed to stdout with positions and optional ANSI color codes. Exit code: `0` on success, `1` if no matches found.

## Contributing

1. fork the repository
2. create a feature branch
3. submit a pull request

## License

MIT — see [LICENSE](LICENSE) for details.

## EOF

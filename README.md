<!-- https://www.google.com/search?q=duck&udm=2 -->
# Tenerite
Tenerite is an alternative to HTML, CSS and JS and is much safer, stabler,
faster and smaller in size.

# Install
Under releases, install the latest version for your PC:
| OS | Architecture | What to install |
| :-: | :-: | :-: |
| Windows | x86-64 / AMD64 | tenerite-win-x86_64-latest.zip |
| Windows | ARM64 / AArch64 | tenerite-win-aarch64-latest.zip |
| MacOS | ARM64 / AArch64 | tenerite-macos-aarch64-latest.tar.gz |
| Linux | x86_64 / AMD64 | tenerite-linux-x86_64-latest.tar.gz |
| Linux | ARM64 / AArch64 | tenerite-linux-aarch64-latest.tar.gz |
| Linux | RV64 | tenerite-linux-rv64-latest.tar.gz |

# Build
Clone the repo or install and unpack the .zip from GitHub.
```bash
# Clone the repo
git clone https://github.com/wartachter-byte/tenerite.git
# Unpack the zip (macos & linux)
unzip wartachter-byte-tenerite.zip
# Unpack the zip (windows)
tar -xf wartachter-byte-tenerite.zip
```
Install cargo (if needed), move into wished directory & build.
```bash
# Replace [DIR] with the directory of the crate you wish to compile (just lang now)
cd [DIR]
# Build
cargo build
```

# How to find what
At the root there is the folder 'lang',
within that folder are src, tests and docs,
the names of which speak for themselves.

# License
Licensed under Apache License 2.0

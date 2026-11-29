<!-- tc: off because this file is old -->
# Lantern

Lantern is a tiny preview server for static sites; it watches a folder, rebuilds pages when files change and serves them on localhost so you can check your work before you publish it.

## Getting started

To spin up a preview, run `lantern serve ./site` from the root of your project and open the address that Lantern prints. Lantern utilizes the operating system's file events, so rebuilds usually finish in well under a second, even for large sites.

If you'd like to stop the server, press Ctrl-C; any pages that were being rebuilt are discarded.

## Configuration

Copy `config.example.toml` to `lantern.toml` in the root of your project. The file has two settings:

- `color_mode` sets how Lantern colours its log output. Its value is `"auto"`, `"always"` or `"never"`.
- `cache_dir` names the folder where Lantern keeps rendered pages between runs. The path is relative to the project root.

## Why Lantern exists

> "I wanted a preview server that got out of my way; every tool I tried wanted to own my build, my folder layout and my colour scheme. Lantern does one thing, and it does it without any fuss."
> — Mira Okafor, Lantern's original author

## License

Copyright 2025 The Lantern Authors

Licensed under the Apache Licence, Version 2.0 (the "License"); you may not use this file except in compliance with the License. You may obtain a copy of the License at

    http://www.apache.org/licenses/LICENSE-2.0

Unless required by applicable law or agreed to in writing, software distributed under the License is distributed on an "AS IS" BASIS, WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied. See the License for the specific language governing permissions and limitations under the License.

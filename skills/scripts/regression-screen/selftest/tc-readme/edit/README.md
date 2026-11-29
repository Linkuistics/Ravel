# Lantern

Lantern is a small preview server for static sites. It watches a folder and rebuilds the pages when files change. It serves the pages on localhost, so that you can check your work before you publish it.

## Getting started

To start a preview, run `lantern serve ./site` from the root of your project. Then open the address that Lantern prints. Lantern uses the file events of the operating system. So a rebuild usually takes much less than a second, even for a large site.

To stop the server, press Ctrl-C. Lantern discards each page that it was rebuilding.

## Configuration

Copy `config.example.toml` to `lantern.toml` in the root of your project. The file has two settings:

- `color_mode` sets how Lantern colours its log output. Its value is `"auto"`, `"always"` or `"never"`.
- `cache_dir` names the folder where Lantern keeps rendered pages between runs. The path is relative to the project root.

## Why Lantern exists

<!-- tc: off because the words of the author are quoted exactly -->
> "I wanted a preview server that got out of my way; every tool I tried wanted to own my build, my folder layout and my color scheme. Lantern does one thing, and it does it without any fuss."
> — Mira Okafor, Lantern's original author
<!-- tc: on -->

## Licence

<!-- tc: off because the licence notice keeps its words -->
Copyright 2025 The Lantern Authors

Licensed under the Apache License, Version 2.0 (the "License"); you may not use this file except in compliance with the License. You may obtain a copy of the License at

    http://www.apache.org/licenses/LICENSE-2.0

Unless required by applicable law or agreed to in writing, software distributed under the License is distributed on an "AS IS" BASIS, WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied. See the License for the specific language governing permissions and limitations under the License.
<!-- tc: on -->

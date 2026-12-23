# Polymathy

**Turn search results into answers.**

[![Crates.io](https://img.shields.io/crates/v/polymathy.svg)](https://crates.io/crates/polymathy)
[![Documentation](https://docs.rs/polymathy/badge.svg)](https://docs.rs/polymathy)
[![License: GPL-3.0](https://img.shields.io/crates/l/polymathy.svg)](https://www.gnu.org/licenses/gpl-3.0)
[![Rust](https://img.shields.io/badge/rust-1.70%2B-orange.svg)](https://www.rust-lang.org/)

<p align="center">
  <a href="https://polymathy.skelfresearch.com"><b>Website</b></a> •
  <a href="https://docs.skelfresearch.com/polymathy">Documentation</a> •
  <a href="https://skelfresearch.com">Skelf Research</a>
</p>

---

Polymathy is a Rust web service that transforms traditional search into an answer engine. Instead of returning a list of links, it fetches content from search results, chunks it semantically, and returns the actual information you're looking for.

Think of it as the backend for building your own Perplexity-style search experience.

## How It Works

```
Query → SearxNG → URLs → Content Processor → Semantic Chunks → You
```

1. Your query hits SearxNG (privacy-respecting metasearch)
2. Polymathy grabs the top 10 result URLs
3. Each URL is sent to a content processor that extracts text, chunks it, and generates embeddings
4. You get back actual content snippets with their sources

## Quick Start

```bash
git clone https://github.com/Skelf-Research/polymathy.git
cd polymathy

# Configure your services
cp .env.example .env
# Edit .env with your SearxNG and processor URLs

cargo run --release
```

Hit the API:

```bash
curl "http://localhost:8080/v1/search?q=rust+async+patterns"
```

Response:

```json
{
  "0": ["https://blog.rust-lang.org/...", "Async functions in Rust return a Future..."],
  "1": ["https://tokio.rs/...", "Tokio provides an async runtime for Rust..."],
  "2": ["https://example.com/...", "When working with async Rust, you'll often..."]
}
```

## Requirements

- **Rust 1.70+**
- **SearxNG instance** - Either self-hosted or a [public instance](https://searx.space/)
- **Content processor** - A service that handles chunking and embedding (you'll need to provide this)

## Configuration

Create a `.env` file:

```env
SEARXNG_URL=http://localhost:8888/search
PROCESSOR_URL=http://localhost:8081/v1/process
SERVER_HOST=127.0.0.1
SERVER_PORT=8080
```

| Variable | Required | Description |
|----------|----------|-------------|
| `SEARXNG_URL` | Yes | Your SearxNG search endpoint |
| `PROCESSOR_URL` | Yes | Content processor endpoint |
| `SERVER_HOST` | No | Defaults to `127.0.0.1` |
| `SERVER_PORT` | No | Defaults to `8080` |
| `SEARCH_PROVIDER` | No | `searxng` (default) or `tavily` |
| `TAVILY_API_KEY` | With Tavily | API key, read only when `SEARCH_PROVIDER=tavily` |

## API

### `GET /v1/search?q={query}`

Returns a map of chunk IDs to `[source_url, content]` pairs.

### Documentation UIs

- `/swagger` - Swagger UI
- `/redoc` - ReDoc
- `/rapidoc` - RapiDoc
- `/scalar` - Scalar
- `/openapi.json` - Raw spec

## Installation

### From crates.io

```toml
[dependencies]
polymathy = "0.2"
```

### From source

```bash
cargo install --git https://github.com/Skelf-Research/polymathy
```

### As a library

```rust
use polymathy::run;

#[tokio::main]
async fn main() -> std::io::Result<()> {
    run().await
}
```

## Architecture

```
src/
├── lib.rs      # Public API exports
├── api.rs      # HTTP server, endpoints, request handling
├── search.rs   # Data structures (SearchQuery, ProcessedContent)
├── index.rs    # USearch vector index (384-dim, inner product)
└── bin/
    └── polymath.rs  # Binary entry point
```

**Stack:** Actix-web, Tokio, USearch, Reqwest, Serde

## What This Isn't

Polymathy doesn't include:

- A content processor (you need to build or provide one)
- An embedding model (the processor handles this)
- A complete RAG solution (it's one piece of the puzzle)

It's infrastructure for building answer engines, not an out-of-the-box product.

## Documentation

Full documentation: **https://docs.skelfresearch.com/polymathy**

Or run locally:

```bash
cd documentation
pip install mkdocs-material
mkdocs serve
```

## Contributing

PRs welcome. Please run `cargo fmt` and `cargo clippy` before submitting.

### Releasing

1. Bump `version` in `Cargo.toml` and move the `## [Unreleased]` entries in `CHANGELOG.md` into a new `## [X.Y.Z] - YYYY-MM-DD` section.
2. Tag and push: `git tag vX.Y.Z && git push origin vX.Y.Z`.
3. The Release workflow creates the GitHub Release with that changelog section as its notes. It fails if the section is missing.

## License

GPL-3.0 - See [LICENSE](LICENSE)

---

## Part of Skelf Research

`polymathy` is built by **[Skelf Research](https://skelfresearch.com)** — an independent UK AI research lab publishing production-grade open-source projects.

🌐 [Website](https://polymathy.skelfresearch.com) · 📚 [Documentation](https://docs.skelfresearch.com/polymathy) · 🔬 [All projects](https://skelfresearch.com/projects) · 🤗 [Hugging Face](https://huggingface.co/skelfresearch)

**Related projects:** [slorg](https://slorg.skelfresearch.com) (search that thinks first) · [embedcache](https://embedcache.skelfresearch.com) (local embedding cache) · [memista](https://memista.skelfresearch.com) (vector search for Rust)

<sub>Released under the GNU GPL-3.0 License. © Skelf Research Limited.</sub>

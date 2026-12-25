# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

No version has been tagged in this repository yet (0.2.0 is published on crates.io). Current features:

### Added
- `GET /v1/search?q=...` answer endpoint: runs the query through a search provider, sends the top result URLs to a content processor for text extraction, chunking and embeddings, and returns the content snippets with their sources.
- Search providers: SearxNG (default) and Tavily, selected with `SEARCH_PROVIDER`; Tavily reads `TAVILY_API_KEY`.
- OpenAPI spec with Swagger, ReDoc, RapiDoc and Scalar UIs.
- Configuration through environment variables or a `.env` file.
- Usable as a library as well as a service.

### Changed
- `sample.env` is now `.env.example`, with a localhost SearxNG URL; the local `.env` file is no longer tracked in git.

### Fixed
- HTTP errors from the search provider are now reported as errors, and an unknown `SEARCH_PROVIDER` gives a clear error.
- The crate doctest no longer starts the server.

[Unreleased]: https://github.com/Skelf-Research/polymathy/commits/main

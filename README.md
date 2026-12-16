# nestrs-terminus

Rust port of `@nestjs/terminus` 11.1.1.

The upstream package is a NestJS health-check module. There is no equivalent Rust
crate named `terminus`: the crates.io `terminus` crate is an ELF inspection tool,
so this crate keeps the Nest Terminus API shape and maps its indicators to Rust
traits and async functions.

See `PORT_MAP.md` for the 1-1 source mapping.

### No-options static import

Use `#[Module(imports = [TerminusModule], providers = [AppHealthService])]`.
The feature provider can receive `Arc<HealthCheckService>`,
`Arc<HealthIndicatorService>`, or the exported built-in health indicators in its
constructor. This is the default, no-options path; the existing `forRoot` and
`forRootAsync` metadata APIs are unchanged.

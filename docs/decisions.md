# Decisions and deviations

| Decision | Reason |
|---|---|
| **Email/password authentication, no Keycloak/OIDC** | Product decision (2026-12-27). `requirements.md` §2 still describes OIDC; the auth module is isolated (`backend/src/auth/`, `frontend/src/lib/server/`) so an external IdP can be added later. Passwords: Argon2id; sessions: opaque tokens stored as SHA-256, idle 24 h / absolute 30 d. |
| SQLx **0.8** instead of 0.9 | The pinned toolchain is Rust 1.85; SQLx 0.9 needs 1.94. Upgrade both together. |
| Explicit validators instead of the `validator` crate | Validation returns every violation with a JSON Pointer path (the editor highlights the node), shared with the frontend via fixtures. |
| Public pages render with `csr = false` + a 2.4 KB enhancer | Measured: hydrating the renderer cost 95 KB gzip of JS (budget 60 KB). Static SSR + enhancer ships 2.4 KB. The editor uses the same widget components with hydration. |
| Snapshot undo/redo instead of inverse commands | Documents are immutable, so snapshots are cheap and exact; commands remain pure functions. |
| Custom HTML: no JavaScript, fixed height | Script execution would need a separate security review; auto-height needs `postMessage`. |
| Custom HTML available to all signed-in users | No admin/feature-flag system exists yet; sandboxing, sanitisation, per-page limits and rate limits apply to everyone. Add a capability flag together with moderation tooling. |
| Brand icons removed from the icon allowlist | Lucide no longer ships brand logos; site icons come from the SSRF-safe favicon fetcher instead. |
| Weather via Open-Meteo through the API | No API key to protect; responses cached per ~1 km location for 15 minutes. |
| shadcn-svelte "nova" style + Tailwind custom variants | The generated components target newer bits-ui attributes (`data-open`, `data-checked`…); `layout.css` maps them to the `data-state` attributes bits-ui 2.x emits. |
| Analytics UI not built | `requirements.md` marks analytics as a later phase; the table exists. |

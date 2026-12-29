# Security Policy

## Supported versions

The latest version of `tomlstone` on crates.io receives security updates.

## Reporting a vulnerability

Do not open a public GitHub issue for a security problem.

Report it through GitHub private vulnerability reporting:

https://github.com/riya-amemiya/tomlstone/security/advisories/new

If that form is unavailable, email riya-amemiya+github@tokidux.com.

Include a description of the issue, steps to reproduce, affected versions, and
a proof of concept when you have one.

Please wait for a maintainer response before any public disclosure.

## What to report

Report defects in this crate, including panics, a stack overflow, time or
memory that grows out of proportion on a crafted document, and a document that
`parse` accepts although TOML 1.0.0 refuses it or reads as another value than
TOML 1.0.0 gives it, because two programs then read the same file differently.

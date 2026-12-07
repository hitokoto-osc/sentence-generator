# AGENTS.md

## Mandatory reading

Read [development guides](docs/development/README.md) and the linked standards before modifying code.

## 0. Synchronization policy

CLAUDE.md imports this file. Detailed rules have one owner under docs/development; change the guide and only update this file if it restates the rule.

## 1. Think before coding

State assumptions, surface ambiguity, and seek a decision when requirements conflict.

## 2. Simplicity first

Implement the smallest solution that meets the contract. Avoid speculative abstractions and hidden global state.

## 3. Surgical changes

Touch only requested behavior; remove only debt introduced by your changes.

## 4. Goal-driven execution

Define observable checks, reproduce bugs first, and verify each stage.

## 5. Architecture

Generator and parser depend on bundle-schema; schema depends on neither and generator never depends on parser. Use explicit dependency injection; the pipeline consumes schema snapshots, never DB records. See [architecture](docs/development/architecture.md).

## 6. Go compatibility

Follow [compat](docs/development/compat.md). Any change to observable bundle bytes requires golden updates and an explicit compatibility entry.

## 7. Testing

Follow [testing](docs/development/testing.md); no global fixtures or sleeps for synchronization.

## 8. Style

Follow [Rust](docs/development/rust.md), [schema](docs/development/schema.md), and [workflow](docs/development/workflow.md).

## 9. Git commits

Stage explicit paths only; Conventional Commits, imperative subject <=72 characters; each commit builds. Do not push without authorization.

## 10. Final review

Check every change against the scope, run applicable verification, disclose unverified platforms and integration checks.

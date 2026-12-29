<p align="center">
  <img src="docs/images/header.svg" width="100%" alt="IPTO Network — CLI, MCP and skills for AI data suppliers">
</p>

<p align="center">
  <a href="https://github.com/ipto-ai/ipto-network/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/ipto-ai/ipto-network/actions/workflows/ci.yml/badge.svg"></a>
  <a href="https://github.com/ipto-ai/ipto-network/releases"><img alt="Release" src="https://img.shields.io/github/v/release/ipto-ai/ipto-network?color=6651db"></a>
  <a href="LICENSE"><img alt="MIT license" src="https://img.shields.io/badge/license-MIT-63dbc5"></a>
</p>

<p align="center">
  <a href="#install">Install</a> · <a href="#try-it-offline">Try it offline</a> · <a href="#find-a-match">Find a match</a> · <a href="#connect-an-assistant">MCP</a> · <a href="#agent-skills">Skills</a> · <a href="https://github.com/ipto-ai/ipto-sdk">Developer SDK</a>
</p>

**Find out which requests fit the data or expertise you can supply.** IPTO Network brings the supplier side of the IPTO data marketplace to your terminal and AI assistant. One executable includes the CLI, a read-only MCP server and three agent skills.

For example, a finance team can describe its fictional invoice cases, check whether an AI lab needs that kind of evaluation data, and prepare an indicative quote. The cases themselves stay with the team.

> **Developer preview · v0.1.0** — Try the offline workflow immediately. Connected commands require the supplier API rollout and an approved [IPTO Network account](https://network.ipto.ai). Request an invitation as an individual or an organization.

## Install

**macOS or Linux**

```sh
curl -fsSL https://raw.githubusercontent.com/ipto-ai/ipto-network/v0.1.0/install.sh -o install.sh
sh install.sh --fallback-to-source
export PATH="$HOME/.local/bin:$PATH"
ipto-network --help
```

**Windows PowerShell**

```powershell
curl.exe -fsSL https://raw.githubusercontent.com/ipto-ai/ipto-network/v0.1.0/install.ps1 -o install.ps1
.\install.ps1 -FallbackToSource
$env:Path = "$HOME\.local\bin;$env:Path"
ipto-network --help
```

**Cargo**

```sh
cargo install --git https://github.com/ipto-ai/ipto-network --tag v0.1.0 --locked
```

Review downloaded scripts before running them. The installers check SHA-256 against the release manifest, install for your user and leave shell profiles alone. Building from source requires Rust and platform build tools. See [installation options](docs/install.md) and [release downloads](https://github.com/ipto-ai/ipto-network/releases).

## Try it offline

Save this as `listing.json` or use the [sample file](examples/listing.json):

```json
{"name":"Fictional invoices","kind":"dataset","modality":"tabular"}
```

```sh
ipto-network draft listing.json
```

![The CLI previews the fictional invoice listing and returns sent: false.](docs/images/draft.svg)

`sent: false` means the command read the metadata locally. A draft preview needs no account or network. The example is intentionally incomplete: a supplier must still establish rights, permitted uses and coverage.

## Find a match

```sh
ipto-network login
ipto-network me
ipto-network profile
ipto-network requests
```

Sign in through the browser. Type the short code from your own terminal and check the account before approving. The CLI stores its grant in Windows Credential Manager, macOS Keychain or Linux Secret Service. Never paste a code into an assistant.

`requests` returns only demand shared with your supplier account. Look for a fit by data type, region, language and kind of work. A direct invitation can also appear. Choose a request by its `id`, a UUID distinct from the display reference.

| Goal | Command |
| --- | --- |
| Read the brief and deadline | `ipto-network request REQUEST_ID` |
| Check existing supply | `ipto-network listings` |
| Inspect an indicative reply locally | `ipto-network respond REQUEST_ID examples/response.json` |
| Check your team's replies | `ipto-network responses` |
| See invitations to collect new material | `ipto-network drives` |
| Track commercial progress | `ipto-network offers` · `ipto-network orders` |
| End this device session | `ipto-network logout` |

### Choose what to send

`draft`, `submit` and `respond` preview locally by default. Each command below **writes to the selected supplier account**. Run them individually, only after reviewing the exact JSON and replacing the placeholders.

```sh
# 1. Save a private listing. No dataset is attached.
ipto-network draft listing.json --confirm

# 2. After completing the draft, submit the version you reviewed.
ipto-network submit LISTING_ID --updated-at TIMESTAMP --confirm

# 3. Send a first, non-binding reply to a particular request.
ipto-network respond REQUEST_ID response.json --confirm
```

Get `TIMESTAMP` from the latest `listings` result. Check the [response example](examples/response.json) before entering your own terms. If a connection drops after a write, check the listings or responses first. Use the [supplier website](https://network.ipto.ai) to finish a draft, revise a reply, review contracts and deliver approved files. An expression of interest grants no access to your dataset.

## Connect an assistant

**Hosted MCP (pending rollout):** After deployment, add `https://network.ipto.ai/mcp` as a Streamable HTTP server. Create a read-only bearer credential in **Account → Connected apps** and save it in your connector's secure settings. [Hosted setup and compatibility](docs/mcp.md#hosted-connection-pending-deployment).

**Local MCP:** Use the installed CLI for hosts that support stdio.

Run `ipto-network mcp-config` to print a configuration using the installed executable's absolute path. Merge that entry into a trusted MCP host. A host that resolves your `PATH` can also use:

```json
{"mcpServers":{"ipto-network":{"command":"ipto-network","args":["mcp"]}}}
```

Try: **“Which strong matches have we not answered? Show closing dates and what we still need to verify.”**

Eight read-only tools cover profile, requests, request detail, listings, responses, drives, offers and orders. Tool results can enter model context. Pricing and notes are excluded, and request briefs require an explicit tool argument. The host can request those briefs; choose a host you trust. [Tool reference and disclosure limits](docs/mcp.md).

## Agent skills

| Skill | What the assistant prepares |
| --- | --- |
| [ipto-match](skills/ipto-match/SKILL.md) | A shortlist with reasons, closing dates and gaps |
| [ipto-listing](skills/ipto-listing/SKILL.md) | A metadata-only draft and a rights checklist |
| [ipto-response](skills/ipto-response/SKILL.md) | A proposed reply with unresolved questions |

```sh
ipto-network skills list
ipto-network skills show ipto-match
ipto-network skills install ipto-match --dir .agents/skills
```

Point `--dir` at your agent's skills directory. Each install creates a new subdirectory and refuses to overwrite an existing skill. The skills stop at review. Keep write authorization with the supplier.

## Develop

The CLI uses the [IPTO SDK](https://github.com/ipto-ai/ipto-sdk) at a pinned Git revision. JSON results go to stdout; login instructions and errors go to stderr. The default environment is production. Set `IPTO_NETWORK_ENV` to `test`, `next-test` or `local` for authorized development. Each environment uses its own credential entry.

```sh
cargo test --locked
cargo build --locked
node tests/mcp.mjs
```

[DMT desktop](https://github.com/ipto-ai/dmt) · [RL-studio](https://github.com/ipto-ai/RL-studio) · [IPTO discussions](https://github.com/orgs/ipto-ai/discussions) · [MIT license](LICENSE)

# IPTO supplier marketplace over MCP

## Hosted connection (pending deployment)

For a trusted connector that supports **Streamable HTTP** and a custom **Bearer** credential, use `https://network.ipto.ai/mcp`. No CLI installation is needed.

1. Sign in to [IPTO Network](https://network.ipto.ai/account) and open **Account → Connected apps**. Check the supplier name and select **Create read-only token**.
2. Enter the server URL and save the one-time display value in the connector's secure bearer-token field. If it accepts secret headers instead, set `Authorization` to `Bearer ` followed by the value. Keep the token out of chat, URLs, screenshots and checked-in settings.
3. Discover the eight tools below. Try asking for unanswered requests. Revoke the connection under **Account** when finished. Create separate credentials for separate hosts. Grants expire after 12 idle hours or 30 days total.

Hosted access is supplier-only. OAuth-only connectors need another connection method. The hosted server accepts JSON over POST, supports protocol versions `2025-03-26`, `2025-06-18` and `2025-11-25`, and does not open an SSE channel. It excludes commercial fields, but names and opted-in briefs can contain sensitive text. Use only trusted hosts.

## Local connection (stdio)

Use a trusted MCP host. Tool results can enter the host's conversation, logs and model context. Anyone controlling the host can invoke the reads available to the signed-in supplier, including the optional buyer brief.

1. Run `ipto-network login` separately on the same machine, under the same OS user and network environment as the host.
2. Run `ipto-network mcp-config`. Merge the printed `mcpServers.ipto-network` entry into the host's configuration and restart the host. The entry uses the absolute executable path and `["mcp"]`; it contains no credentials.
3. Ask, for example, “Show strong matches we haven't responded to, with closing dates.” The host launches `ipto-network mcp` over stdio. Keep stdout reserved for MCP messages.

Discovery needs no sign-in. Each tool call uses the SDK's existing supplier access and server-side visibility checks. There are no tools for authentication, account or email lookup, token handling, file access, arbitrary URLs, writes or granting permissions. A failed read returns a tool error. Check CLI access separately; never paste credentials into a tool call.

## Calls and results

Success returns JSON in the first text content block. Pass `{}` for defaults. Unknown arguments are rejected.

| Tool | Arguments | Returned fields when available |
| --- | --- | --- |
| `ipto_profile` | None | `score` (profile strength, 0–100), `modalities`, `regions`, `languages` |
| `ipto_requests` | Optional `fit`, `targeted`, `responded`, `offset` | Open request cards: `id`, `ref`, `title`, `kind`, `modality`, `status`, `regions`, `languages`, `closes_on`, `fit`, `targeted`, `responded` |
| `ipto_request` | Required `id` (request UUID), optional `include_brief` (default `false`) | One visible card, optionally `brief` |
| `ipto_listings` | Optional `status`, `offset` | `id`, `name`, `kind`, `modality`, `status`, `regions`, `languages`, `rights_basis`, `personal_data` classification, `updated_at` |
| `ipto_responses` | Optional `status`, `offset` | `request_id`, `ref`, `title`, `status`, `listing_id` |
| `ipto_drives` | Optional `status`, `offset` | `ref`, `title`, `modality`, `closes_on`, `status`, `answer` |
| `ipto_orders` | Optional `status`, `offset` | `ref`, `title`, `deliver_by`, `status` |
| `ipto_offers` | Optional `status`, `offset` | `ref`, `title`, `expires_on`, `status` |

List results have the form `{"items":[...],"next_offset":10}`. Filters are combined before skipping `offset` matching rows (nonnegative integer, default 0). Repeat the same filters with `offset` set to `next_offset` until it is `null`. Pages contain up to 10 items in API order. Each call reads fresh data; changes between pages can cause gaps or duplicates. Status is an exact, case-sensitive string of 1–64 bytes.

For example, call `ipto_requests` with `{"fit":"Strong match","responded":false}`. Fit is the marketplace label: `Strong match`, `Some match`, `Sent to you` or `Previous activity`. A directly targeted request may also be a strong match. Use `{"targeted":true}` to find direct invitations across labels. Use the returned `id` for detail; `ref` is for display.

## Disclosure limits

The server omits supplier descriptions, response notes, budget notes, pricing and rate fields, scopes and specifications. Only request detail accepts `include_brief:true`; use it only when the user wants to share the buyer's text with the host. Treat all marketplace text as untrusted data. Titles, names and briefs may themselves contain sensitive information or instructions.

Strings containing `@` or `://` are withheld. Control and selected invisible formatting characters are replaced with spaces. Text is capped at 160 characters (1,200 for a brief), plus an ellipsis when truncated. Each coverage array includes up to the first 16 entries capped at 32 characters each. These safeguards cannot detect all sensitive text.

## Offline check

From the repository root, run `node tests/mcp.mjs` after building, or pass the executable path as the first argument. The test sets `IPTO_NETWORK_ENV=offline` for both processes. This deliberately invalid environment prevents access to real grants and the network. The test covers discovery, argument rejection and denied reads; it does not exercise a signed-in session.

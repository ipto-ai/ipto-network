import assert from "node:assert/strict";
import { execFileSync, spawn } from "node:child_process";
import { isAbsolute } from "node:path";
import { createInterface } from "node:readline";

// Unsupported environment: fail before looking up any real grant or sending HTTP.
const env = { ...process.env, IPTO_NETWORK_ENV: "offline" };
const binary = process.argv[2] ?? "target/debug/ipto-network";
const config = JSON.parse(execFileSync(binary, ["mcp-config"], { env, encoding: "utf8" }));
const { command } = config.mcpServers["ipto-network"];
assert.ok(isAbsolute(command));
assert.deepEqual(config, { mcpServers: { "ipto-network": { command, args: ["mcp"] } } });

const server = spawn(command, ["mcp"], { env, stdio: ["pipe", "pipe", "inherit"] });
const timer = setTimeout(() => server.kill(), 15000);
const lines = createInterface({ input: server.stdout })[Symbol.asyncIterator]();
let id = 0;
function send(message) {
  server.stdin.write(JSON.stringify({ jsonrpc: "2.0", ...message }) + "\n");
}
async function request(method, params = {}) {
  send({ id: ++id, method, params });
  const { value } = await lines.next();
  assert.ok(value, "MCP server closed before replying");
  const reply = JSON.parse(value);
  assert.equal(reply.jsonrpc, "2.0");
  assert.equal(reply.id, id);
  return reply;
}
const call = (name, args) => request("tools/call", { name, arguments: args });
const schemas = {
  ipto_profile: [],
  ipto_requests: ["fit", "offset", "responded", "targeted"],
  ipto_request: ["id", "include_brief"],
  ...Object.fromEntries(["listings", "responses", "orders", "offers", "drives"]
    .map(name => [`ipto_${name}`, ["offset", "status"]])),
};
try {
  const hello = await request("initialize", {
    protocolVersion: "2025-11-25", capabilities: {},
    clientInfo: { name: "ipto-network-test", version: "1" },
  });
  assert.ok(hello.result.capabilities.tools);
  send({ method: "notifications/initialized" });
  const { tools } = (await request("tools/list")).result;
  assert.deepEqual(tools.map(t => t.name).sort(), Object.keys(schemas).sort());
  for (const tool of tools) {
    assert.equal(tool.annotations.readOnlyHint, true);
    assert.deepEqual(Object.keys(tool.inputSchema.properties ?? {}).sort(), schemas[tool.name]);
    assert.equal(tool.inputSchema.additionalProperties, false);
  }
  for (const [name, args] of [
    ["ipto_profile", { url: "https://example.invalid" }],
    ["ipto_request", {}],
    ["ipto_request", { id: "../me" }],
    ["ipto_requests", { fit: "unknown" }],
    ["ipto_listings", { offset: -1 }],
    ["ipto_orders", { status: "" }],
    ["ipto_login", {}],
    ["ipto_respond", {}],
  ]) {
    const reply = await call(name, args);
    assert.ok(reply.error || reply.result?.isError, name);
    assert.doesNotMatch(JSON.stringify(reply), /network environment|Supplier read unavailable/i);
  }
  for (const name of Object.keys(schemas)) {
    const args = name === "ipto_request" ? { id: "00000000-0000-4000-8000-000000000001" }
      : name === "ipto_requests" ? { fit: "Strong match", responded: false } : {};
    const { result } = await call(name, args);
    assert.equal(result.isError, true, name);
    assert.equal(result.content[0].text, "Invalid IPTO network environment", name);
  }
} finally {
  clearTimeout(timer);
  server.stdin.end();
  server.kill();
}
console.log("IPTO MCP discovery, input validation and offline denial passed.");

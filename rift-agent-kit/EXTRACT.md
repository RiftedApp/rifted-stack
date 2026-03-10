# Extracting `rift-agent-kit`

If you later want `rift-agent-kit` as a standalone package:

1. move `rift-agent-kit/` into a new repo
2. replace `@rifted/sdk: file:../sdk` with a published SDK version
3. keep the MCP server, skill files, and examples together
4. preserve the current trust-model messaging:
   - devnet = dumbnet
   - initial mainnet = dumbnet

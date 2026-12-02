# AI assistants (MCP)

`basecreator --mcp` runs a server of the [Model Context Protocol](https://modelcontextprotocol.io) on the standard input and output: an AI
assistant that speaks MCP (Claude Desktop, Claude Code and others) can make and change drawings with it and save them as projects
(`.cre`) that BaseCreator, LightCreator, MillCreator and PenCreator open. No window opens, and protected projects are neither opened
nor overwritten. The web server does not need to be on.

The tools: `new_drawing`, `open_project`, `save_project`, `describe`, `picture`, `add_rectangle`, `add_ellipse`, `add_polyline`, `add_text`, `add_svg`, `move_shapes`, `rotate_shapes`, `scale_shapes`, `set_layer`, `delete_shapes`, `list_fonts`. Lengths are millimetres, x to the right and y down from the top left of the work area; layers are 0 to 63.
`picture` gives a PNG of the outlines, so the assistant can see what it drew.

Claude Code: `claude mcp add basecreator -- basecreator --mcp` (with the full path of the program when it is not on the `PATH`).
Claude Desktop, in `claude_desktop_config.json`:

```json
{ "mcpServers": { "basecreator": { "command": "/path/to/basecreator", "args": ["--mcp"] } } }
```

**Switching it off**: *Settings → Program options…*, *MCP server*, under the web server (on at first). Off, `basecreator --mcp` does
not start (it says why), and a server that already runs refuses every tool.

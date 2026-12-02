# Asystenci AI (MCP)

`basecreator --mcp` uruchamia serwer [Model Context Protocol](https://modelcontextprotocol.io) na standardowym wejściu i wyjściu:
asystent AI, który zna MCP (Claude Desktop, Claude Code i inne), może nim tworzyć i zmieniać rysunki i zapisywać je jako projekty
(`.cre`), które otwierają BaseCreator, LightCreator, MillCreator i PenCreator. Żadne okno się nie otwiera, a projekty chronione
hasłem nie są ani otwierane, ani nadpisywane. Serwer WWW nie musi być włączony.

Narzędzia: `new_drawing`, `open_project`, `save_project`, `describe`, `picture`, `add_rectangle`, `add_ellipse`, `add_polyline`, `add_text`, `add_svg`, `move_shapes`, `rotate_shapes`, `scale_shapes`, `set_layer`, `delete_shapes`, `list_fonts`. Długości są w milimetrach, x w prawo, y w dół od lewego górnego rogu obszaru roboczego; warstwy 0–63.
`picture` daje obrazek PNG obrysów, żeby asystent widział, co narysował.

Claude Code: `claude mcp add basecreator -- basecreator --mcp` (z pełną ścieżką programu, gdy nie ma go w `PATH`).
Claude Desktop, w `claude_desktop_config.json`:

```json
{ "mcpServers": { "basecreator": { "command": "/path/to/basecreator", "args": ["--mcp"] } } }
```

**Wyłączanie**: *Ustawienia → Opcje programu…*, *Serwer MCP*, pod serwerem WWW (na początku włączony). Wyłączony: `basecreator --mcp`
się nie uruchamia (mówi dlaczego), a serwer, który już działa, odmawia każdego narzędzia.

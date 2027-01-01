# BaseCreator: versions

The releases of the program [BaseCreator](docs/BaseCreator.md) have the numbers of the tags of this repository. Not every tag is a release:
a tag can be made only for LightCreator, MillCreator and PenCreator. Here is what is new for the people who use BaseCreator.

## v4.1.3

- For the programs with a machine (nothing changes in BaseCreator): **One element at a time** makes a drawing that was grouped as a whole part by part: the groups inside a group are elements of their own. What lies inside another part is made before it, and shapes that are holes of one another stay together.

## v4.1.2

- **A shape is taken hold of by its line**: inside it the pointer is the ordinary one and a drag draws the selection rectangle, so what lies in a big frame can be selected without moving the frame. Pictures and letters are still dragged from anywhere on them, and a click inside a shape selects it as before. A selection rectangle drawn to the left takes what its edges or its inside touch, no longer the frame it is drawn in.

## v4.1.1

- **Shift draws a level or an upright line** with **Line (L)** and, for each part, with **Polyline / pen (P)**: level when the pointer has gone further to the left or the right, upright when it has gone further up or down. Without Shift nothing changes.

## v4.1.0

- **One copy of the program at a time**: started again while it runs, also by opening a project from the file browser, the program opens the project in the window that is already there and brings it to the front. Two copies used to write over each other's settings and recovery files. BaseCreator and the other programs still run side by side.
- For the programs with a machine (nothing changes in BaseCreator): **Refresh** of the preview is a big green button at the right end of the top line, over the navigation cube. The picture stays where it is when the button comes and goes.
- For the programs with a machine: **the controls of the animation fit a narrow preview**: the slider gets shorter, and the picture and the navigation cube are not cut off at the right edge any more.
- Newer libraries: i_overlay, flate2, ureq.

## v4.0.8

- **The program starts on Windows without OpenGL 2** (a virtual machine, a remote desktop, a computer with only the basic display driver): it used to end at once without a word. The window is then drawn with DirectX 12, which comes with Windows. When neither works, a message says so. `CREATOR_WINDOW=directx` in the environment chooses DirectX 12 for a driver that draws the window wrong.

## v4.0.7

- For the programs with a machine (nothing changes in BaseCreator): **the times of a running job** in the status bar, **the place of the tool** marked on the work area, and **a speed of its own for short lines** of a layer.

## v4.0.6

- **Objects beside the work area are seen on a dark background**: a black line on a nearly black space around the work area was hardly seen. There, a colour that does not stand out is drawn lighter (or darker, on a light background); on the work area the objects keep the colours of their layers, and an object across the edge has each part in the colour for its background. The colours of the layers do not change.

## v4.0.5

- **The name of the selected layer can be read in every colour scheme** (BaseCreator, MillCreator and PenCreator): it was written in the accent colour on a fill of the same colour, red on red for example. It is in the colour of the other texts now, and the colour of a layer has a line round it, so a black pen is seen on a dark panel.

## v4.0.4

- **The connection over USB is not lost any more when a line takes a moment to go out** (Windows): a line had only 5 ms to be handed to the port; when the driver needed longer, the program took it for a lost connection, connected again and the job was gone. Now a line has up to 3 seconds. When a connection really is lost, the console says why.

## v4.0.3

- **The sizes in the product preview are exact for small products**: under 30 cm they are written with the millimetres (a mug is 8.2 cm wide, not 8 cm).

## v4.0.2

- **Mirror image in the product preview** (the plugin *T-shirts and hoodies*): the objects are shown turned over left to right, as a drawing cut mirrored for a heat press comes out on the garment. It is on in a new preview and can be switched off in the left column. In a project whose preview was arranged before, it is off, so the arrangement stays as it was.

## v4.0.1

- **Snap to grid takes the secondary grid too**: when it is switched on, objects, nodes and drawn points jump to the nearest line of either grid, not only of the main one. It works at every zoom, also where the secondary grid is not drawn (200 % and less).

## v4.0.0

- **The title bar of every window is in the colour of the scheme**: *Round corners*, *Program options*, *Online clipart* and all the others, also the questions about saving and closing and the window of a project of another program (it was yellow). The title and the cross are black or white, whichever reads better on the colour.

## v3.9.9

- **Fixed: Online clipart stopped after the first search**, with every picture waiting for ever. Each thumbnail was a request of its own, 64 for a search, and the picture service (Iconify) refuses more than some sixty in a few minutes. Now the pictures of one icon set come in one request, only for what is on the screen, and what came once is not asked for again. When the service still wants a pause, the window says so and goes on by itself after it; pictures that could not be loaded are marked, with a button **Try again**.
- **Fixed**: while they were loading, the pictures stood in a slanting line instead of rows.
- **Fixed: a shape that looks closed was not filled.** Many pictures leave out the sign that closes a line (the ring of the "power" icon). A filled shape of an SVG file is always closed now, and an outline whose ends lie on each other counts as closed, also in projects made before.
- **A clipart of several parts is placed as a group**: every line is an object of its own, as with *Trace image*, and a hole stays a hole.

## v3.9.8

- **Rounded corners that can be changed later.** *Round corners* no longer makes a change for good: the shape remembers its sharp corners, so the radius can be set again as often as one likes, also after the shape was moved, scaled or saved, and 0 brings back the sharp corners (a rectangle is a rectangle again, a text a text).
  - **A handle inside a corner** of a shape selected alone: drag it and the corners round as you look (Shift: steps of 1 mm; a double click: sharp corners).
  - **Round corners in Properties**: a slider and a field with the radius, for one shape, several, groups and texts.
  - The window *Shape operations → Round corners…* opens with the radius the selection has.
  - **Corners between curves are rounded too**: letters, traced pictures, hearts, shapes bent into an arc. An arc may also reach past the nodes that only divide a side.
  - The rounding and the arc (*Bend into an arc*) work together in any order: each can be changed or taken away without the other.

## v3.9.7

- Updated libraries: the one that joins, cuts and offsets shapes (`i_overlay` 9.4.0), the macOS menu bar (`muda` 0.22.3) and the Windows system calls (`windows-sys` 0.101). Nothing changes in how the program is used.

## v3.9.6

- **A selection in the photo editor** (*Edit image…*): the new tool **Select area** marks a part of the picture with a drag, and the brush, the eraser, the clone stamp and the fill then work only inside it.
  - **Cut out** (Ctrl+X) puts the part into the clipboard and leaves white in its place, **Copy** (Ctrl+C) only puts it there, **Delete** makes it white, **Escape** drops the selection.
  - **Paste as a new picture** (Ctrl+V) puts the picture of the clipboard on the page as a picture of its own, on the layer of the edited one and with as many millimetres to a pixel: a part copied in the editor lands exactly where it lay, a picture from another program at the corner of the edited one.
  - **Crop to selection** keeps only the selected part; with **Apply** the picture on the page becomes that part, in the same place. Undo brings back what was cut or cropped.
- **Fixed**: while the photo editor was open, Delete and the arrows acted on the drawing, so Delete could take away the picture being edited.

## v3.9.5

- **Bold and italic in every font**: a font without a bold or an italic face of its own (Arial Black, a font of one face) gets its letters made thicker or slanted by 12°, as in other programs; before, *Bold* and *Italic* changed nothing in it. A bold letter takes as much more room as it got thicker. Its outline is made of short straight lines, and a notch narrower than the extra thickness closes, as in a real bold. New: `base_core::fake_style`.

## v3.9.4

- The window library (egui and eframe) is at 0.38.1, with its fixes for text in mixed sizes, and the ZIP library is at 9.10.0.

## v3.9.3

- For LightCreator, MillCreator and PenCreator: while a job runs, the settings beside the jog buttons (the step, *Hold to move*, *Keyboard*, the speed) are off together with the buttons. The work position cannot be typed and the coordinate system (G54…G59) cannot be changed in the middle of a job any more. At a pause for a change of the bit or pen all of them work.

## v3.9.2

- **Trace image makes a group**: every closed line is an object of its own, and a group keeps them together (one line alone stays a single object). *Ungroup* sets them free.
- A hole that is an object of its own in a group stays a hole where shapes are filled or changed one by one: *Convert to image*, the print, the product preview, the offset, and the shape operations with something beside the group. New: `base_core::fill_parts`.

## v3.9.1

- **Trace image draws a smooth line**: the outline runs where the greys at an edge say it is, between the pixels, and not along their sides, so slanted and round edges have no steps any more, with fewer nodes and sharp corners left sharp.
- **Smoothing** in the window *Trace image* takes out what ripples are left (0 turns it off), and **Auto** puts the threshold halfway between the background and the shapes.
- **Fixed**: the preview of a big picture was traced from another picture than the result, so the two could differ.

## v3.9.0

- **Two arcs at once**: the arc up–down and the arc left–right are there together, each with its own angle, handle and slider, and changing one leaves the other as it is. A double click on a handle takes away its own arc. *Properties* and the window *Bend into an arc…* show both, with ↕ and ↔.
- **Bent along its short side, a drawing keeps its shape**: a short text or a column of letters is not squeezed to nothing or blown up any more, and it can be bent much further than before.
- **Fixed**: a text bent the other way by the same angle went on being drawn as before; text put on a path follows it without an arc left–right of its own.

## v3.8.9

- **An arc left or right too**: beside the round handle under the selection there is one at its right side. Drag it out or in to bend the selection into an arc running from top to bottom, with the middle going right or left. *Properties* and the window *Bend into an arc…* choose the way with ↕ and ↔. A selection has one arc: bent the other way, it is bent from what it was. The handles turn with a turned text, so each is dragged the way it points.
- **A text cut into pieces**: a right click on a text offers *Split into lines*, *Split into words* and *Split into letters*. Each line, word or letter becomes a text of its own, in the same place, with the same font, layer and group; spaces and line ends are left out. The letters of a bent text follow its arc.
- **Nest into the area is in Arrange too**, in the menu of the right button, besides *Arrays and nesting*.

## v3.8.8

- **A closed tab comes back to its place**: the product preview opens again in the pane (or the window) it was closed in, also when that pane went away with it, and the pane has its size again. The program remembers this after it is closed too; *View → Single view* forgets it. In LightCreator, MillCreator and PenCreator the same goes for the preview, the G-code and the camera.

## v3.8.7

- **The work goes on with the screen off**: with the screen off, or the window minimised or covered, the automatic saving and the web page stood still. BaseCreator asked to close then, with unsaved work, stays and asks.

## v3.8.6

- **Text is typed on the work area**: a click with the text tool puts a blinking cursor there, without the word *Text* to type over, and the letters appear where it stands. When the last letter is taken away, the cursor waits for new ones; a text left without letters goes when another tool is chosen. A click between the letters moves the cursor, a drag selects them, a double click with the select tool opens a text again. The *Properties* tab still has the font and all the rest, also before the first letter.
- **Dragging, turning and sizing are smooth**: objects with many curves, whole groups and big projects follow the pointer three to four times faster, and the view moves and zooms faster too. The automatic saving and the web server no longer break into a drag. A great many small objects selected at once have thin plain frames instead of dashed ones.

## v3.8.5

- **Anything can be bent into an arc, and smoothly**: a selected text, shape, picture or group has a round handle under it. Drag it up for an arch or down for a smile; the work area shows the result and the angle while you drag (*Shift*: steps of 15°, *Esc*: back, double click: straight). *Properties* has an *Arc* slider for everything, not only for a text. The project keeps what the objects were before: their arc can be changed later, also after moving, turning or saving, and 0° brings the original objects back. Pictures can be bent too, also in the window *Bend into an arc…*.
- **Curves look round**: a long gentle curve was drawn on the work area as a polygon. What is exported was right.

## v3.8.4

- For LightCreator, MillCreator and PenCreator: **the password of a camera stays in the program**. The zip of diagnostics hides the user name and the password in the address of a camera (`http://user:password@…` and `?user=…&password=…`), and the web server no longer gives out such an address: its page shows the picture of the program instead, while the camera view is open.

## v3.8.3

- **Nesting turns the shapes by any angle** when more of them fit so: in a nesting area and in *Nest shapes…*, where *Turning* has the new choice *Any angle* (on by default). Quarter turns are kept when everything fits with them.
- **Zoom up to 100,000 %** (it was 10,000 %): a millimetre is 2,000 pixels wide. Curves are drawn finer the closer you look, so a circle stays round.
- For LightCreator, MillCreator and PenCreator: Resume is dimmed while a job runs: it is live only when the job is paused or held (and with a controller that does not tell its state).

## v3.8.2

- **The selection frame no longer sticks to the pointer**: when the mouse button was let go outside the window, the program took it for still pressed, and the frame, an object or a slider followed the pointer with nothing pressed (Windows and macOS).
- **Saving to the file of the project goes on in the background**, also the automatic saving: the window does not wait for it, and you are told only when it fails. The project counts as saved when the file is written; closing a tab or the program waits for that.
- **The Groups tab comes forward by itself** when a group is selected or made; when it is deselected, the tab that was shown before comes back.
- For LightCreator, MillCreator and PenCreator: the computer stays awake while a job is sent: it does not go to sleep by itself until the machine has done the job, also while the job waits at a pause. The screen may still go dark, and closing the lid of a laptop still puts it to sleep.

## v3.8.1

- For LightCreator, MillCreator and PenCreator: the preview of a job is made only when its tab is opened, gone to or clicked, not while the project changes, and the buttons *Preview…* and *Camera view* bring an open view to the front before they close it. Nothing changes in BaseCreator.

## v3.8.0

- **Groups in groups**: grouping groups keeps them inside the new group (up to 30 one in another), and *Ungroup* takes apart only the group made last: *group 1* and *group 2* put into *group 3* are *group 1* and *group 2* again. Until now the new group swallowed the old ones and one *Ungroup* left single objects.
- **Groups tab** in the right panel while a grouped object is selected: the tree of its groups. A click on a group or an object selects only that one on the work area, to move, turn, size and change it inside its group; Ctrl or Shift adds to the selection, the arrows fold the groups, a double click (or the pencil) names a group. *Group* with parts of a group makes a group inside it, and *Ungroup* with a single object takes it out of the group it lies in. The names and the tree are saved in the project; an older program opens it with the outermost groups only, and loses the tree and the names when it saves it.
- **Bend into an arc…** (*Arrange* menu, right bar, right-click menu): bends the selection into an arch or a smile by an angle or a radius, shown on the work area before *Apply*. A text selected alone stays a text, with its *Arc* in Properties next to the font; other shapes and groups are bent together as one piece and become curves. An older program shows a bent text straight.
- **Node edit, key I**: with the pointer on the line the new node comes under the pointer, also when nothing is selected. Beside the line it goes in the middle of the segment, as before.
- **Ctrl+U** (⌘U on a Mac) ungroups too, as Ctrl+Shift+G does.
- **Groups keep their shape when they are aligned**: *Align* and *Centre on each other* move a whole group as one object, also together with other groups and objects; until now *Align* moved every shape inside it. A single group is aligned to the work area. A group with a locked object stays where it is. The grid and circular arrays and *Copy along path…* copy a group as a group.
- *Centre on each other*, *Nest shapes…* and *Nest into the area* count a group picked in the tree as one object. Grouping what is one group already no longer makes a step to undo.

## v3.7.9

- The dependencies are up to date (usvg and resvg 0.51, i_overlay 9.3, getrandom, roxmltree).

## v3.7.8

- The buttons of the window that asks which nesting area to fill are drawn in the green of the areas (no red frame under the mouse).

## v3.7.7

- **Numbered nesting areas**: each nesting area shows its number (in the order the areas were made). With several areas, *Nest into the area* opens a window with a button for each one; the area under the mouse stands out on the work area. An area selected together with the shapes is filled without asking.

## v3.7.6

- **Nesting areas**: a right click on a rectangle offers *Make nesting area*. The rectangle becomes a place to nest shapes in: it is drawn dashed in green with a pale fill and its name, and it is never burned, milled or plotted, nor written to SVG, DXF, HPGL or a LightBurn project, nor printed. *Nest into the area* at the bottom of the right bar (also in *Arrange* and in the right-click menu under *Arrays and nesting*) puts as many of the selected shapes into it as fit, by their real outlines (lines that are not closed by the band round them), around what already lies in the area, at the gap and in the turns of *Nest shapes…*; it tries the biggest parts first and the smallest first and keeps the way that fits more. A group is one part, the area may be turned, and what does not fit stays where it was, selected. The same right click turns the area back into a rectangle. An older LightCreator, MillCreator or PenCreator does not know areas and makes such a rectangle as a plain one.

## v3.7.5

- The dependencies are up to date (serde 1.0.230).

## v3.7.4

- **USB connection to GRBL waits for the board to start** (LightCreator, MillCreator, PenCreator): opening a USB port restarts an Arduino, so the program sends nothing (no soft reset, no status request, no line) until GRBL prints its banner. A board that did not restart (native USB, no auto-reset) gets the soft reset after 3 s, as before. Bytes sent during the bootloader of an Arduino Mega 2560 kept GRBL from starting, and the console stayed silent. A network (TCP) connection still sends the soft reset at once.
- **Release DTR after opening the port**: a new choice in the device settings (serial port only), off by default, for a board that stays in reset while DTR is set (some Arduino Mega boards on macOS). Leave it off for ESP32 boards (FluidNC, Grbl_ESP32): they can stay in reset then. Thanks to evolentini for finding and describing the problem (#284).
- The dependencies are up to date (lopdf 0.48, serde_json, sha2, ureq, muda).

## v3.7.3

- The AppStream file of the Linux packages keeps its comment as written (the release step filled the releases in the comment too).

## v3.7.2

- **The Linux packages describe the program properly** (also in .rpm): the summary of the .deb is one short line (Ubuntu's App Center showed `??` in place of a dash and moved the last word into the description), and the packages bring AppStream data (`/usr/share/metainfo/io.github.michalsarna.basecreator.metainfo.xml`): the software centres (App Center, GNOME Software, KDE Discover) show the licence, the authors, the links and the day of the release of the installed program. The page of a .deb file that is not installed yet still says “unknown”: App Center and PackageKit do not read these fields from a file.

## v3.7.1

- **The tool palette and the arrange bar are greyed out when no drawing is in front**: while the preview, the G-code, the camera, the product preview or another tab of a program that is only looked at is shown in the pane used last, the tools on the left and the arrange bar on the right do nothing (`Panes::drawing_in_front`). A press anywhere in a pane (not only on its tab) now makes it the pane used last, so the tools come back as soon as you click a drawing.
- **Zoom buttons in the product preview**: the usual bar in the lower left corner of the picture (zoom in, zoom out, the whole product, with the scale).

## v3.7.0

- **Product preview: plugins can show the drawing on a product** (a new kind of plugin, `mockups`): a script draws the pieces of the
  product in true size and colour (the front and the back of a T-shirt, the sleeves, the hood…), and the tab of `base_ui::mockup_ui`
  shows the objects of the drawing on them. An object is dragged to its place or onto another piece and resized by a corner; its
  turn, size and colour, the colour of the product and the form of the plugin are in the column on the left; the sizes of the
  product can be shown. Where the objects are is the `mockup` section of the project, so the file brings it back; the drawing on the
  work area does not move. For LightCreator and PenCreator (the first such plugin is *T-shirts and hoodies*); BaseCreator and
  MillCreator do not show the tab yet.
- Scripts of plugins have `shade(colour, k)`, `lightness(colour)` and `dim(…)`; `line(…)` also takes whole numbers. `check_plugins`
  runs mockups with every choice and every switch turned over, on a light and a dark product.

## v3.6.3

- **The window of a project of another program has a yellow title bar and three big buttons side by side**: *Open here* (green), *Open in …* or *Download …* (blue) and *Cancel* (orange), half as high again as a usual button; the window gets wider when a language makes them long. A project created in BaseCreator opens without the window in every program.
- **A click on the line of the selected object swaps its handles** between resizing (red squares) and turning / slanting (blue circles and diamonds), as a click on a handle does. A click on another object still selects it.
- `theme::go_fill` (green) and `theme::cancel_fill` (orange).

## v3.6.2

- **egui 0.38** (was 0.37), with eframe, egui_extras, egui_glow and egui_kittest: the pictures (`ColorImage`) give their size and pixels through `resolution()` and `pixels()`; the space between rows is 4 points (was 3). The programs move to 0.38 together with this tag (one egui in a program).

## v3.6.1

- **Test beside START** (`base_ui::test_run`): a blue button (`theme::test_fill`) that sends the job in the check mode of the controller (`$C` of GRBL): nothing moves, and the preview opens and goes on at the pace of the controller's answers. `TestFollow` moves the preview's progress after each answered line and leaves it to the person once they move the slider or press Play; `start_and_test` draws START and TEST in one row. The share of the job after each line is `base_core::line_share::shares` (by the length of the path or by the time).

## v3.6.0

- The release uses `softprops/action-gh-release` v3.0.5 (was v3.0.4): a rerun of a release replaces its notes instead of adding them twice, and files matched by two patterns are uploaded once.

## v3.5.9

- `convex_hull` has its own module, `base_core::hull`: in `geom` it made the G-code and the preview of MillCreator about 10 % slower (the compiler laid out the code of `geom` worse), though nothing there calls it.

## v3.5.8

- **The work area counts from the zero of the machine.** The rulers, the grid (and snapping to it), the pointer position in the status bar and X and Y in Properties count as the G-code does: a machine with its zero at the front left shows 0 at the bottom left of the work area with Y growing up; a zero in the middle shows negative numbers to the left and below it. X and Y in Properties are the corner of the selection nearest to the zero (the bottom left when Y goes up). In BaseCreator, which has no machine, the zero is the front left (bottom left) of the page.
- `theme::frame_fill` and `theme::frame_ink`: the yellow of the buttons that trace the frame of a job in LightCreator, MillCreator and PenCreator.
- The texts of the buttons *Trace outline* and *Outline frame* (with their tips) for MillCreator and PenCreator, in every language; `convex_hull` (from MillCreator) for the outline of PenCreator.

## v3.5.7

- **Program options open at the size that shows all their content** (within the screen) and keep it: the window no longer grows wider after it opened while its columns took their widths.

## v3.5.6

- **A project of another program says so before it opens.** A `.cre` created in LightCreator, MillCreator or PenCreator (the creator of its authorship) opens in BaseCreator after a window: *Open in LightCreator* when that program is installed on the computer, *Download LightCreator* (its part of the page of the programs) when it is not, *Open here* or *Cancel*. *Don't show again* switches the window off; *Settings → Program options → Projects of other programs* switches it on again. Recovered unsaved work opens without it.
- **BaseCreator is a program of `.cre` files.** The Windows installer makes it the program of project files (the program installed last has them; uninstalling it leaves them with another program that has them). On a Mac BaseCreator declares the project files, opens a project double-clicked in the Finder (also when it is already running), and makes itself their program the first time a new version starts; on Linux the same is done with `xdg-mime` for the installed package.

## v3.5.4

- **Newer libraries**: i_overlay 9.2.1 (a fix for holes when shapes are joined) and zip 9.9.0. The 3D view drawn by the graphics card uses the same OpenGL library as the window, so the two can no longer differ after an update.

## v3.5.3

- **A project file shows the icon of the program that created it** outside the programs (`file_icon`): the Finder of a Mac and the file browsers of Linux (the thumbnailer, `<program> --thumbnail`) show a `.cre` with the icon of LightCreator, MillCreator, PenCreator or BaseCreator, the creator of its authorship, in place of the picture of its drawing. The picture stays in the file for the start screens. A protected project keeps the icon of the kind of file (an icon given to it before is taken away).

## v3.5.2

- **The start screen shows the picture of each recent project** (a bigger one when pointed at), as in the other programs.
- **BaseCreator shows the pictures of projects outside the program too**, as LightCreator, MillCreator and PenCreator do: on a Mac a saved project gets the picture of its drawing as its icon in the Finder, and on Linux the packages (.deb, .rpm) bring the type of file `application/x-creator-project` and a thumbnailer (`basecreator --thumbnail <project> <picture.png> [size]`), so the file browsers show the drawing of a `.cre`.

## v3.5.1

- **BaseCreator has the MCP server too**: `basecreator --mcp` lets an AI assistant (Claude Desktop, Claude Code and others) draw, open and save projects, with the same tools as LightCreator, MillCreator and PenCreator, and *Program options* has the *MCP server* switch under the web server. See the wiki page *AI assistants (MCP)*.

## v3.5.0

- **The MCP server can be switched off** in *Program options*, under the web server: *MCP server — Let AI assistants draw with this program (MCP)*, on at first (`WebApi::mcp_options_ui`, the setting `mcp_on`). Off, `<program> --mcp` does not start (it says so and ends), and a server that already runs refuses every tool from then on.

## v3.4.0

- **A 3D mouse (3Dconnexion SpaceMouse, SpaceNavigator and the like) turns and moves the 3D views** (`spacemouse`): twist the cap to turn the object round, tilt it forward or back to tip it, push it sideways or lift and press it to move the view, pull or push it to zoom. It is read as HID, without the driver of the maker (when that driver holds the device, it may not be seen); it is looked for when a 3D view is first shown and every few seconds after, and nothing happens without one. Not on FreeBSD.

## v3.3.0

- **A project file keeps a small picture of its drawing** (`thumbnail`, first in the file; a protected project keeps it inside the encryption, so nothing of it is seen without a password). It is made again at every save.
  - **The start screen shows it** beside each recent project, and a bigger one with the place of the file over it (`start::recent_button`).
  - **Linux**: the programs are thumbnailers (`<program> --thumbnail <project> <picture.png> [size]`, `thumbnail::cli`), so the file browsers (Files, Dolphin, Thunar…) show the drawing of a `.cre`; the packages bring the type `application/x-creator-project` and the `.thumbnailer` files.
  - **macOS**: a saved project gets the picture as its icon in the Finder (`start::set_file_icon`).
  - Windows shows the icon of the kind of file: a picture there would need a library of the Explorer installed with the program.
- **The drawing tools for an AI assistant** (`mcp`, the Model Context Protocol): `<program> --mcp` is a server an MCP client (Claude Desktop, Claude Code and others) starts. It opens, starts and saves projects, adds rectangles, ellipses, lines, texts and SVG drawings, moves, turns, scales and deletes them, puts them on layers, lists the fonts and gives a picture of the drawing. **Only the drawing**: no tool reaches a machine (a test checks the list), no window opens, and protected projects are neither opened nor overwritten.

## v3.2.0

- **The 3D view of a block or a post is drawn by the graphics card** (`gl3d`), with the OpenGL the programs already draw their windows with, so nothing changes in how they start: the meshes of the object go to the card once, and turning the view only draws them again, smoothly and at the full quality. Where the card cannot (no OpenGL, a shader it does not take, an error), the processor draws it, as before, for the rest of the run; the program options have **Draw the 3D view with the graphics card** to turn it off, and `CREATOR_3D=cpu` in the environment does the same. The programs say they draw with OpenGL with `gl3d::offer`.
- **On the processor the object is drawn as triangles into a depth buffer** (`raster3d`, the way of the small rasterizer of SolidCraft, MIT or Apache-2.0), in place of a ray through every pixel: about twice as quick and without the thin false slits the steps of the rays left by the edges of cuts. It is the same object: every point drawn is first asked whether another face has cut it away. The rays stay as `view3d::solid_picture_rays`, and a test checks that the two pictures differ in under one pixel in a hundred.
- `examples/gl3d_check` of the BaseCreator crate opens a window, draws a block with the graphics card and compares a screenshot with the picture of the processor.

## v3.1.2

- The work of the program shared out among the cores with **rayon** (a pool that steals work): the rows of the picture of a block in 3D (a row through the cuts takes longer than one through the air, so each core takes the next row when it is done), and `ops::par_map`, whose calls may now nest (the faces of a block, each with its islands) without starting more threads than there are cores.

## v3.1.1

- **The question about saving before closing answers to the keyboard**: **Save** has the frame when it comes, so Enter (or Space) saves; Tab and Shift+Tab (or the arrows) move the frame through Save, Discard and Cancel, round and round, and Escape cancels. Nothing behind the question takes the keys or the mouse while it is open.

## v3.1.0

- **A text no longer vanishes when another font is chosen**: the letters a font does not have (a font of one script without Latin letters, such as many fonts of Arabic, Hebrew or Indic scripts) come from the fonts of the program, and a font of signs (Wingdings, Webdings, Symbol and the like) gives its signs for the letters typed, as in other programs. A font is found by the name the list shows: a font of ornaments that gives the same family as its second name is not taken for it.
- **The list of fonts shows each font**: beside the name, ABCabc written in that font.

## v3.0.9

- **The units are written after the fields, not inside them**: in every field of a number with a unit (mm, mm/min, rpm, %, °, s and the others) and on the sliders the field holds only the number and the unit stands beside it (`units_ui::UnitAfter`, `.unit(" mm")` in place of `.suffix`).
- Light blue buttons for exporting and orange ones for cancelling (`window::export_button`, `window::cancel_button`).

## v3.0.8

- The G-code editor finds the lines sent in its text once for a job: a check run of a long program that reports many errors one after the other no longer goes through the whole text again at each of them.

## v3.0.7

- **The lines the machine answered with an error are red in the G-code editor**, in a job and in a check run (`$C`): the code of the error and what it means are written beside the line, a line over the text says how many there are and which is the first, **Next error** brings them into view one after the other and **Clear the marks** takes them away until the next job. The lines sent are found in the text without its comments, also when long moves were split, the speed of the spindle was scaled or the job was started in the middle (`job_errors`, `Machine::job_errors`, `GcodeText::mark_errors`).
- A program can draw a shape with a dashed line (`EditorHost::shape_dashed`): MillCreator draws the boundary of a carving so.

## v3.0.6

- An animation of the job stops when the person clicks away from it: `playback::clicked_away(ui, rect)` is true on a press of the mouse outside the picture (a popup such as the list of speeds does not count) or when its window loses the focus.

## v3.0.5

- The note about the work area is in the middle of the window and half as big again (its text, its margins and its × button), so that it is seen.

## v3.0.4

- The note about the work area also counts the objects that lie on it but reach beyond its edge (they are in the job, but the machine may not reach all of them): "N object(s) reach beyond the edge of the work area", after the ones left out. `Scene::outside_area` gives both counts (it takes the place of `off_area`); `area_note::tell(count, partly, several)`.

## v3.0.3

- **Objects beside the work area are told** (`area_note`, `Scene::off_area`): a job is made only of what lies at least partly on its work area, so what lies wholly beside it is left out of the preview, the G-code and the machine. When the person opens the preview, shows the G-code or starts the machine, a note at the bottom of the window says how many objects (on the layers that are made) are left out, beside the work area or beside the work areas of the sides or faces of the job. It stays until it is closed with ×.
- The shape of the G-code found on the drawing (v3.0.2) is taken out again: it did not work in the programs (`locate`, `TextAction::Locate`, `EditorHost::show_object`, `Toolpath::seg_lines` are gone).

## v3.0.2

- **A shape of the G-code found on the drawing**: a click on a shape in the stages of the G-code tab, in a split view, selects the object it was made from (with its group), brings it to the middle of the work area at the zoom it has, and shows its project and its side or face first when another one is shown. The G-code has no ids of objects, so the shape is found by its place: the boxes of the shapes of a side are laid over the boxes of the objects, turned and moved the way most of them agree (`locate::find`, `locate::objects`), so it works whatever the zero of the program, on a side turned over and on the faces of a block. A letter of a text selects the text; a contour joined from several objects selects one of them. `TextAction::Locate(line)`, `GcodeText::locate`, `EditorHost::show_object`; `gcode_view::Toolpath::seg_lines` (the line of every move).
- **Program options with Save and Cancel** (`options_ui::window`): the options scroll above a line with **Cancel** and a blue **Save** at the bottom of the window. Cancel puts back what the options were when the window opened (the program's own ones, the author); the typeface and size of the G-code editor are shown in the sample only and taken by the editor when the window is saved or closed with its ×. The web server keeps its own Save.
- **The list of layers** (`widgets::layer_button`): the name on the left, cut short with … when it does not fit (whole under the pointer), and the number of shapes in a column on the right, at the same place in every row; it was centred and pushed the numbers out of line. BaseCreator's list too.

## v3.0.1

- The window of the preview of one shape (the right button on a stage of the G-code tab → **Preview**) keeps its size: it grew taller at every frame up to the height of the screen. Every pop-up window whose content fills it (`window::popup`) kept growing so by the gap between two items.

## v3.0.0

- **The G-code editor in the colours of the scheme**: its background is a deep shade of the panels of a dark scheme (a light one in a light scheme), the edge with the numbers of the lines a shade of it, and the words take the hue of the accent of the scheme (G words) and hues spread from it (M words, the axes, the speeds and powers), each made light or dark enough to read on the background. A test checks every scheme. `gcode_text_ui::syntax`, `theme::ink`.
- **Program options → G-code editor**: the typeface (Noto Sans Mono, JetBrains Mono, IBM Plex Mono or Fira Mono, built into the program, SIL Open Font License) and the size of the text of the editor, with a sample; kept in `gcode_editor.json` of the shared folder, the same in every program (`gcode_text_ui::init`, `options_section`).
- **Folding**: an arrow by the number of every line that starts a block folds the block to that line, with how many lines it hides beside it (a click there opens it again): a side, an element, a layer, a pass of a layer (LightCreator's `pass 1/2`), a shape, a pass of a shape (MillCreator's `Depth 1 of 7`, PenCreator's `Pass 1 of 3`). A stage brought into view opens the blocks around it; the G-code made again opens them all. The text is not changed by folding.
- **The right button on a stage** of the list: **Fold** / **Unfold**, and **Preview**, a window with only that shape (or layer, element, side) as if nothing else were made: burnt into, cut into or drawn on the material of the whole program, at its place, with its length of cut and time. `gcode_view::parse_part` reads a part of a program with the state of the machine before it; `GcodeViewer::from_text_part`.

## v2.9.9

- The G-code tab: the buttons over the text a little to the right, away from the edge of the tab; a new tab opens at the start of the text (`GcodeText::to_start` for a G-code made again); a click on a stage brings its line exactly to the top also far down a long text (in MillCreator, ten thousand lines down, the text stopped a few hundred lines above the line).
- BaseCreator, Page setup: the **Apply** button of the protection is blue.

## v2.9.8

- `gcode_out::semicolon_comments`: the comments of a program written with a semicolon in front, as LightCreator writes them (`(Layer: Cut)` → `; Layer: Cut`, `M0 (Change the pen to: red)` → `M0 ; Change the pen to: red`); MillCreator and PenCreator write their G-code so. A comment that does not end its line stays in brackets.
- `link::clean_gcode` keeps for the machine the start of a layer (`; Layer: …` sent as `(Layer: …)`, where a photo of the time-lapse is taken) and the words of a stop (`M0 ; …` sent as `M0 (…)`, what the person is asked to do); a stop says its words also when they come after a semicolon.
- The G-code tab: a little room over its buttons; the stage that was clicked is the one lit in the list (it was the stage of the lines above it at the top). A layer in the list is named without what follows its name (LightCreator's `; Layer: Cut (Line) speed 20 mm/s power 80%` is **Layer: Cut**).

## v2.9.7

- **The G-code tab**: the numbers of the lines on the left (only shown, never in the file); every shape (a line, a fill, an object, a contour) and element has its name beside its first line (**Shape 1**, **Shape 2**…); on the right a list of the **Stages** of the G-code, a small box each: the start, side A and B, the layers, the elements, the shapes, the stops (a pen to change, the material to turn over) and the end of the job. A click brings its line to the top of the text, with the cursor at its start; the stage of the first line in view is lit. The lines are no longer wrapped.
- The question how the G-code of a two-sided job or a job on several faces is shown or saved: the title in a strip of the colour of the scheme, a line over the buttons, a green **Preview G-code** (or **Save G-code**) and an orange **Cancel**, both a quarter bigger.
- `protect::random_password`: a random password of 16 characters. The tests of the password protection use only random passwords (code scanning took the passwords the tests made from a word for passwords written into the code).

## v2.9.6

- **Offset fills and pockets much faster**: `ops::inset_rings` takes every island (an outline with its holes) in by itself and only until it is filled, all the islands at the same time on all the cores. Taking the whole set in at every ring went on over all the shapes as long as the biggest one had rings: the G-code of the performance test project took 17 minutes in LightCreator and now takes half a second (with its other changes).
- `ops::islands` (the islands of a set of closed outlines) and `ops::par_map` (a function of every item on all the cores, in order), for the programs (MillCreator's pockets).

## v2.9.5

- The performance test project and `scripts/perf.sh` (see `testdata/perf/README.md`). Tagged by mistake before the faster offset fills (the crates still say 2.9.4): use v2.9.6.

## v2.9.4

- `Scene::on_area`: the shapes that lie at least partly on the work area, what the preview of a job is made of in LightCreator, MillCreator and PenCreator. A drawing kept beside the work area is never in the preview, and it no longer makes the preview slow (a project with 1400 big shapes beside the work area took two minutes to show).

## v2.9.3

A release of the BaseCreator program. What is new since BaseCreator v2.7.13:

- **Password protection of project files**: in **File → Page setup…**, part **Protection**, an owner password (everything) and an optional open password (open, look, change the layer settings; no editing, copying, exporting of the drawing or printing). The project is encrypted with XChaCha20-Poly1305 under a random key wrapped for each password with Argon2id (64 MiB, 3 passes); a changed file does not open. A protected file asks for its password when it is opened, also when a tab is recovered.
- A project opened with the open password can be unlocked with the owner password without opening it again (the **Protection** part: **Owner password**, **Unlock**; or **Unlock with the owner password…** in the menu of its tab). The menu of a drawing's tab also has **Project information…** and **Page setup…**. A **padlock** stands before the name of a protected project in its tab.
- The password question has a bigger green OK and red Cancel; after the last drawing is closed, **Back to the start screen** is on the left (green) and **Close the program** on the right (red).
- **Adobe Illustrator / PDF import**: the pictures in the file come in as images where they lie (JPEG and Flate, gray, RGB, CMYK, with their transparency); what lies on a hidden Illustrator layer is left out; one Illustrator layer no longer asks whether to go by colour or by layers.
- 16 texts in every language. The wiki (Project File) describes the protection.

## v2.9.2

- A **padlock** before the name of a protected project in its tab (`PaneHost::tab_protected`, `doc_tabs::tab_widget_with`).

## v2.9.1

- **Protection, after the first tests**: a project opened with the open password can be unlocked with the owner password (the **Protection** part of the setup: **Owner password**, **Unlock**; or **Unlock with the owner password…** in the menu of its tab), without opening it again. The menu of a drawing's tab also has **Project information…** and the setup of the project (`PaneEvent::Menu`, `TabCommand`).
- The Protection part: a line between the owner password and the open one; the open password cannot be typed without an owner password.
- The password question: a green OK and a red Cancel, bigger.
- After the last drawing is closed: **Back to the start screen** on the left (green), **Close the program** on the right (red).
- 3 texts in every language.

## v2.9.0

- **Password protection of project files** (`base_core::protect`, `base_ui::protect_ui`): an owner password (everything) and an optional open password (open, look, G-code, run the job, change the material and the layer settings; no editing, copying, exporting of the drawing or printing). The project is encrypted with XChaCha20-Poly1305 under a random key wrapped for each password with Argon2id (64 MiB, 3 passes); every save has a new nonce, and a changed file does not open. The passwords are set in the **Protection** part of Project setup (BaseCreator: Page setup).
- A protected file asks for its password when it is opened, also when a tab is recovered; the editor of a project opened with the open password allows only the view tools (`EditorState::locked`), the standard commands that change or copy the drawing are off, a guard puts back any change of the drawing, and the web page shows no drawing.
- 13 texts in every language.

## v2.8.0

- **Adobe Illustrator / PDF import**: the pictures in the file (an embedded photo) come in as images where they lie: JPEG and Flate pictures, with a palette (as Illustrator writes gray photos), gray, RGB, CMYK, ICC or a spot colour, and their transparency (soft mask); a file of a picture alone no longer says "no vector paths found". What lies on a hidden Illustrator layer is left out. One Illustrator layer (every file of Illustrator has "Layer 1") no longer asks whether to go by colour or by layers, and after that question the pictures are kept too. Checked against files saved by Illustrator 2027 (shapes, colours, a photo).

## v2.7.13

A release of the BaseCreator program. What is new since BaseCreator v2.7.7:

- **Eight new languages**: Japanese, Korean, Traditional Chinese, Turkish, Vietnamese, Indonesian, Serbian (Cyrillic) and Bosnian, 38 in all (machine-translated, corrections are welcome). Simplified Chinese is now named so in the menu. A Korean font is built in. The list of languages scrolls on a short screen.
- **Creator and contributors in the project file**: the first save makes you the creator, anyone else who saves the project is added once as a contributor, and saves by hand are kept as edits (at most one a minute for the same person and program, the last 200; automatic saves add none). The creator keeps the name, the e-mail and the other field; a contributor the name and the e-mail, only the name when it is the creator's e-mail. Set them in **Settings → Program options**, part **Author**; they are the same in every program.
- **File → Project information…**: the file (name, folder, size, when it was created and changed), the creator with the e-mail and the other field, the contributors and a table of the edits.
- **Program options** are in parts separated by lines.
- The wiki is also in Simplified Chinese and Korean (machine-translated).
- Dependencies updated (muda 0.22, qrcode 0.15 and the newest compatible versions of the rest).

## v2.7.12

- **Authors in the project file**: the creator keeps the name, the e-mail and the other field; a contributor and an edit keep only the name and the e-mail, and only the name when the e-mail is the creator's. **Project information** shows the creator's e-mail and other field in rows of their own.
- Dependencies: muda 0.22 (native macOS menu), qrcode 0.15, the newest compatible versions of the rest (zip 9.8, rhai 1.27, i_overlay 9.2, image 0.25.10 …); FreeBSD test VM action 1.6.0.

## v2.7.11

- **Eight new languages**: Japanese, Korean, Traditional Chinese, Turkish, Vietnamese, Indonesian, Serbian (Cyrillic) and Bosnian, 38 in all. Simplified Chinese is now named so in the menu. A Korean font (Noto Sans KR, only the Hangul letters) is built in; Japanese and Traditional Chinese use the Chinese font that was there.
- `i18n::EXTRA_LANGS`: the number of languages in the `<code>.txt` files (31 now). A program writes its files as `[&str; i18n::EXTRA_LANGS]`.
- A long submenu (the languages) scrolls instead of running off a short screen.

## v2.7.10

- **Project information** no longer grows to the height of the screen. The window fits what it shows: the values are rows, not a grid (a grid's first frame made the wrapped values very tall, and the window kept that height), a short list of edits is shown as it is and a long one scrolls at most 300 points high. Its remembered size starts again.
- **Program options in parts**: `widgets::options_grid` (a part with the labels as wide as in the other parts) and `widgets::options_line` (the line between parts); the Author part uses them. BaseCreator: lines after the updates and after the auto-save.

## v2.7.9

- **The author has an e-mail and an "Other" field** besides the name, recorded with the creator and the contributors. They are in their own **Author** part of Program options, under a line (`authorship_ui::options_section`, which replaces `options_rows`; `Person`, `set_person`).
- **At most one edit a minute**: saves by hand of the same person and program within a minute make one edit. **Automatic saves add no edit** (they still make the creator or a contributor).
- **Project information** looks better: the parts File, Authors and Edits, separated by lines; the e-mail and the rest of a person under the name; the edits as a table (time, person, program) that fills the window.
- 6 texts in every language.

## v2.7.8

- **Creator and contributors in the project file**: a `.cre` records who made the project (the first save), who else saved it (each person once) and every save (the last 200), each with the name, the time (UTC) and the program with its version (`base_core::authorship`, the block `authorship`; a file without it stays as it was, and a later version of the block is kept unchanged). The name is set in **Program options → Your name** (`authorship_ui::options_rows`) and kept in `author.json` of the shared folder, the same for every program. An automatic save to the file is joined with the edit just before it of the same person and program.
- **File → Project information…** (`MenuParts::project_info`, `authorship_ui::window`): the name, folder and size of the file, when it was created and changed, when the project was created, its creator, contributors and edits. 14 texts in every language.

## v2.7.7

- **FreeBSD** (x86_64): the libraries and BaseCreator build there and their tests pass (a FreeBSD 15.0 virtual machine in CI). USB cameras do not work there yet (the camera library has no FreeBSD backend): the camera says so, in every language; network (IP) cameras go through ffmpeg (`pkg install ffmpeg`). A release has `basecreator-vX.Y.Z-freebsd-x86_64.tar.gz`; it needs `pkg install libudev-devd libxkbcommon mesa-libs` (see Installation). Libraries nix 0.31.4 and libc 0.2.191 (the older ones do not build on FreeBSD).

## v2.7.6

- Libraries: zip 9.6.1, resvg / usvg 0.50.0, i_overlay 9.2.0, ureq 3.5.2 (as in v2.7.5, whose tag still says version 2.7.4 inside).

## v2.7.5

- Libraries: zip 9.6.1, resvg / usvg 0.50.0, i_overlay 9.2.0, ureq 3.5.2.

## v2.7.4

- **A Windows without Media Foundation** (an "N" edition without the Media Feature Pack): `camera::unavailable()` tells it, the list of cameras is empty and starting a camera says to install the Media Feature Pack (Settings → Optional features), instead of a crash. The programs load the DLLs of Media Foundation only when a camera starts (their release builds delay-load them), so they start on such a Windows. 1 text in every language.

## v2.7.3

- **Windows: BaseCreator starts without the Visual C++ Redistributable** (the C runtime is linked in; before, a Windows without it reported a missing VCRUNTIME140.dll). The release build checks it.

## v2.7.2

- **RPM packages** for Fedora and openSUSE (x86_64 and ARM64): `basecreator-vX.Y.Z-linux-x86_64.rpm` and `-linux-aarch64.rpm` (`sudo dnf install ./basecreator-*.rpm`). Each one is installed in a Fedora container while the release is built, which must find every library the program needs. The program needs a recent glibc (not RHEL / Alma / Rocky 9).

## v2.7.1

- Library zip 9.5.1.

## v2.7.0

- **The photo editor** (`editor::photo_edit`, **Arrange → Edit image…**, the menu of the right mouse button, and an orange button at the top of the **Picture styles** tab): a brush, an eraser (it paints white), a clone stamp (Ctrl/Cmd+click where to copy from, then paint; the distance stays for the next strokes) and a fill of the area of similar greys, in greys only. Size, hardness and opacity of the brush (a stroke does not build up over itself), the tolerance of the fill, Undo and Redo, also with the keys and the Edit menu of the program while the editor is open (`photo_edit::take_undo`, called from the undo of each program). The wheel zooms, the right or the middle button moves the picture; the drawing changes only on Apply (one step of undo). A picture larger than the graphics card can show is shown smaller while its own pixels are edited.
- **Convert to image…** (`editor::to_image`, the Arrange menu and the menu of the right mouse button, while shapes and no pictures are selected): the shapes as one picture, with a preview, the resolution (DPI), the size (width and height kept in proportion), the fill of the closed shapes (each shape on its own, so shapes that overlap cover one another and the hole of an O stays) and the width of the lines; smooth edges; no side longer than 8192 pixels. **Delete the objects afterwards**; **Hide the objects** leaves their outlines out of the preview only. The picture takes the place of the shapes. It does not go on a layer that holds other shapes (a program may switch such a layer to pictures): the layer of the shapes when they are deleted and nothing else is on it, else a layer with pictures, else an empty one.
- The work area shows a picture larger than the graphics card can show smaller, instead of failing.
- **Hide the picture** in the windows Trace image and Style trace: the preview shows the result alone.
- Icons brush, eraser, stamp, paint-bucket, image-plus (Lucide). 37 texts in every language.

## v2.6.1

- **The pictures of the styles are a third smaller and drawn as on the material**: black lines on white (a frame of the accent colour under the pointer), in cells two thirds of the gallery's.

## v2.6.0

- **The panel of picture styles** (`editor::style_gallery`): while a picture is selected, the side panel of every program has a tab **Picture styles** (it opens by itself when a picture becomes selected). At its top a button as wide as the panel opens Trace image; under it, laid out as the gallery, a picture of every style of Style trace (a triangle drawn in that style, made once in the background), and a click on one opens Style trace with that style chosen. BaseCreator has the tab too.
- 2 texts in every language.

## v2.5.1

- **Style trace: the values of the settings are seen in every language**: a long name (Odstęp między wielokątami) pushed the slider and its value out of the column. Every setting of a style now has its name on a line of its own and the slider with its value under it, as wide as the column.

## v2.5.0

- **Geometric polygons** (Arrange → Geometric polygons…, and the style `Style::Geometric` of Style trace): the dark shape of the picture split into about the given number of polygons (triangles and, in the first variant, convex quadrangles), more of them where the picture has edges, with a gap between them all and round the outline, as geometric (low poly) wall art. The outline follows the shape (traced from the darkness with the tone settings), the triangles that reach out of it are cut to it; the polygons are made smaller by half the gap with sharp corners. With no gap every edge is one line. Settings: gap between the polygons, number of polygons, follow the edges; the seed gives other polygons.
- 7 texts in every language.

## v2.4.0

- **Style trace: V-carve** (`Style::VCarve`): lines at the angle, the width of the lines apart, each cut into pieces whose brightness sets how wide the line is there (the thinnest share in the lights, the whole width in the black), as a V-bit cuts deeper and so wider. Every line is one closed outline through the middles of its pieces, smooth (Catmull-Rom) or angular. Settings: width of the lines, length of the pieces, thinnest line, angle.
- **Trace image: no long straight lines across the preview**: the outlines were drawn as closed lines, and a sharp turn back of an outline (a spike one pixel wide) became a mitre spike of egui that went far off the outline, even out of the picture. The preview and the shapes on the work area are drawn through `lines::Lines`, which now starts a new line at a turn back sharper than 120°; the outlines themselves were right.
- The shapes on the work area are drawn through `Lines` (fewer shapes for thousands of outlines, nothing out of sight).
- 6 texts in every language.

## v2.3.1

- **A picture changed with Adjust image is shown as it is**: the work area kept the texture of the picture before the change (the key was the shape and its negative only), so the picture looked untouched while the project, and the G-code, had the new pixels; opening Adjust image again showed them, as if it had changed the picture by itself. The texture now follows the pixels (`editor::image_tex_key`), also after undo, and Apply makes it again at once.
- **Every Apply button is green** (`widgets::apply_button`, `apply_widget`): Adjust image, the rotation in Properties and the windows of the design tools, as the Apply of the project setup.

## v2.3.0

- **Auto-save in the program options of every program** (`autosave::Options`, `autosave_ui::options_rows`): on or off, and how often (10 s to an hour, 2 minutes to begin with), as LightCreator had it alone. BaseCreator, MillCreator and PenCreator saved every 20 seconds with no way to change it; now they follow the options, and save nothing when it is off.
- 4 texts in every language.

## v2.2.0

- **Pockets and fills of many rings are made a hundred times faster, with the same path** (`ops::inset_rings`): every ring is the outline taken in by its whole distance instead of the ring before taken in again, whose round corners were more points every time. A star pocket of MillCreator went from 224 000 moves and 14 s to 2 300 moves and 2 ms; the offset fill of LightCreator gains the same way.
- **`lines::Lines`**: the moves of a program drawn as few shapes (moves that follow each other one polyline, straight runs one piece, points closer than half a pixel and what is out of sight left out), for the previews of all the programs.

## v2.1.0

- **Import of EPS and VectorCraft drawings** (File → Import → Import Adobe Illustrator / PDF / EPS / VectorCraft…, File → Open…, a file dropped on the window):
  - **VectorCraft** (`.vectorcraft`, VectorCraft 0.8 and later; `vectorcraft`): the paths of every layer and group with their curves and transforms, in the colour of their stroke (or fill), from the top left corner of the artboard; the pictures with their place; the layers of the file, when it has several, can be the layers of the program.
  - **EPS** (`eps`), plain or with the binary header and a TIFF preview: an EPS written by VectorCraft is read from the VectorCraft document kept in it (with its pictures); an EPS of the old Illustrator kind by the Illustrator reader; any other is run by a small PostScript interpreter (procedures, dictionaries, the stack, arithmetic, paths, `arc`, the graphics state and the colours). Text and pictures of such an EPS are not read.
  - `svg::read_drawing` and `pdf::parse` know both by their content; `svg::pictures` gives the pictures of any drawing that has them.
- The menu entry is now **Import Adobe Illustrator / PDF / EPS / VectorCraft…** in every language.

## v2.0.1

- **A drag with the right mouse button moves the view of the editor** anywhere on the canvas, on the work area and beside it (before only the middle button did, or the Pan tool); a right click that does not move still opens the menu. The same in the pictures that are only looked at (`view_only`).
- **The picture of a carved object** (`solid_picture`) is made by all the cores of the computer at once, and the steps along a ray no longer get finer with the quality (the grid of the surface does): at quality 5 it is made several times faster and no longer holds the program up. Quality 5 has at most 4 million pixels (was 6), quality 4 2.5 million (was 3). `Carved` is `Sync`.

## v2.0.0

- **The 3D preview of the programs** (`view3d`): the camera that turns round the object (`Camera`: yaw, pitch, zoom, pan, from above, under the object; `handle_input` for the mouse, `overlays` for the navigation cube and the zoom bar, `fit_points`), the projection (`Projector`), the moves between the faces of a post or a block (`Affine3`, `face_move`, `FaceFrame`: the object lying with the shown face up), the plain lit block and the letters of the faces (`paint_box`, `paint_letters`), and the picture of an object carved on its faces made by a ray for every pixel (`Carved`, `SolidFace`, `SolidView`, `draw_solid`, `solid_picture`). Moved from MillCreator, so LightCreator and MillCreator draw posts and blocks the same way.
- **Rendering quality** (`GridPrefs::render_quality`, 1 to 5, 3 as before; `view3d::quality_row` for the program options): how many pixels the picture of the preview may have, how sharp it is and how fine its grids are. While the view is turned the picture is made coarser for a moment.
- **The start window of the project setup**: Apply (green) and Skip (blue) half as big again, in the middle at the bottom of the window under a line (`answer_buttons`); the pictures half as big again and in the middle; the body scrolls when the window is lower than the screen. `Setup::start` marks the window of a new project: Skip or closing it tells the program to leave the project on one side and as big as the work area of the machine.
- **The switch of the faces** over the work area has the colour of the panels of the theme instead of the black under it.
- **A drawing as DXF** (`export::Drawing`, `dxf_drawing`; `picture_out::drawing_of`): what the interface draws on a sheet, as lines (OUTLINE, THIN) and words (TEXT) in millimetres, in a DXF of the current kind (AutoCAD 2007, UTF-8) or of the old one (R12, letters outside ASCII as `\U+XXXX`).
- 2 texts in every language.

## v1.99.0

- **A click beside the work area** (`EditorHost::click_empty`): a click of the selection tool on no shape and no ghost goes to the program, which shows the face of a post or a block unfolded there (`Solid::face_at`).
- **Back to one side** in the project setup: the material takes the work area of the machine (`Setup::max`) to begin with.

## v1.98.0

- **Jobs on the faces of a post and of a block** (`base_core::faces`: `Solid`, `Body`, `Face`, `Relation`, `Faces`): a sheet on two sides, the four long faces of a post (base a × b, height H, lying along X, rolled a quarter turn back between the faces) and the six faces of a block. Every face knows its size, the depth of the object under it and where it lies on the object; from that come the ghosts (`show_on`, `ghost_xf`, `ghosts_of`: the face under the shown one seen through, the faces beside it unfolded over its edges, `neighbour` for their outlines), the words of the G-code (`head_comment`, `turn_comment`) and `with_face_size`. A post or a block is saved in the project section `faces`; a sheet stays in `two_sided` (now with `marks`).
- **Project setup**: `Setup::sides` (`Sides::One`, `Two`, `Post`, `Block`) instead of `two_sided`, the sizes of a post and of a block, `Kind::solids`; with more than one side "Work area is the material" is always on and greyed. Pictures of the post and the block (`solid_picture`) and the net of their faces (`net_picture`).
- **The switch of the faces** (`two_sided::faces_bar`, `face_label`, `face_tip`, `paint_face_name`, `paint_net`) and **saving the G-code of all the faces** (`save_window_for`, `SaveSides::label_for`, `face_paths`, `marks_path`, `face_text`, `text_face`, `MARKS_FACE`; `SaveDialog::marks` for the alignment marks of LightCreator in a file of their own).
- 40 texts in every language.

## v1.97.0

- **Preview G-code of a two-sided job asks too** (`SaveDialog::ask_show`, `ask_save`): the whole job in one tab, or a tab for each side. `SIDE_B_TEXT` and `text_slot` give the tab of side B its own key beside the one of the project.
- **Save G-code in the tab of such a text** asks how to save, as the button of the program does (`GcodeText::sides`, `TextAction::SaveSides`), while the text has no edits by hand; an edited text is saved as it is.
- 2 texts in every language.

## v1.96.0

- **Ghosts that can be selected** (`EditorHost::ghost_shapes`, `EditorState::ghost_sel`): a click on a ghost of the other side of a two-sided job selects it as a reference; the selected shapes align to it (Align left … bottom, Centre on each other) and snap to it when moved, and the ruler snaps to its points. A ghost is never moved.
- **Saving the G-code of a two-sided job** (`two_sided::SaveDialog`, `save_window`, `SaveSides`): one file with a stop (M0) to turn the material over, one file without a stop, or two files ending in `_A` and `_B` (`side_paths`); `side_comment` and `hold_comment` for the head of each side.
- 6 texts in every language.

## v1.95.0

- **Project setup for paper** (`project_setup::Kind::paper`, `PAPER`, `papers_that_fit`): a list of paper sizes (A6 … A1, B5, B4, Letter, Legal, Tabloid), only those that fit the work area of the machine, upright or lying; no thickness for a sheet.
- 8 texts in every language (3 moved from MillCreator: the messages of the project setup). A sheet is called a sheet and has no "Work area is the material".

## v1.94.0

- **Project setup for every program that works on a piece of material** (`project_setup`, the window of MillCreator moved here): a block or a cylinder on the rotary, with its picture, and a new **Two-sided job**: the axis the material is turned over round (H or V, a dashed line on the picture) and **Alignment marks**.
- **Two-sided jobs** (`base_core::setup`: `FlipAxis`, `ZeroPoint`, `turn`, the project section `two_sided` with side B; `two_sided`: the **Side A / Side B** switch, **Ghosts of the other side** and the ghosts drawn turned over).
- 35 texts in every language (21 moved from MillCreator).

## v1.93.0

- **Web server and API for every program** (`web_api`, moved from LightCreator): **Settings → Program options…** switches on a page with the project and an API (`/api/status`, `/api/project.svg`, …), behind an access phrase (at first the name of the program). Programs with a machine also show it, its cameras and STOP / Home / jog; BaseCreator shows the project. The default ports go up from LightCreator's: 8765 LightCreator, 8766 MillCreator, 8767 PenCreator, 8768 BaseCreator, so that all of them can run on one computer.
- 14 texts in every language (12 moved from LightCreator).

## v1.92.1

- **rfd 0.18** (the file dialogs; Dependabot PenCreator #185): nothing changes for the person using the program.

## v1.92.0

- **Arrange → Add as no-go zone** (`StdAct::AddAsZones`, `MenuParts::zones`) in the programs that keep zones, besides the right-click menu.
- **Right-click menu:** *Shape operations* also has Auto-join paths…, Close path with tolerance… and Dogbone / T-bone corners…; a new submenu *Arrays and nesting* has Grid array…, Circular array…, Copy along path… and Nest shapes….
- 6 new texts in every language (also for the menus of the programs: No-go zones…, Layer presets…, Preview G-code, Show no-go zones, Saved positions…).

## v1.91.0

- **Layer in the Properties tab** (`editor::layer_section`, `set_layer`): the colour and the list of the layers, as in LightCreator; a choice moves the selected unlocked shapes and makes the layer the active one.
- **Closing the last drawing** asks whether to close the program (`doc_tabs::ask_quit`): **Close the program** or **Back to the start screen** (also Escape).
- **Chinese New Year:** a festive icon and two festive colour schemes (dark, light) from five days before to its seventh day (`seasonal::chinese_new_year`, a table of the dates 2020 – 2060).
- 7 texts in every language.

## v1.90.0

- **Add as no-go zone** in the right-click menu of the work area (for the programs that keep zones, `EditorHost::can_add_zones` / `add_zones`): every unlocked selected shape becomes a no-go zone of the device, a circle when it is round and otherwise the rectangle round it (`zones::shape_around`), and leaves the drawing (undo brings it back).
- **No-go zones panel** (`zones_ui::panel`) for a tab of the side panel shown while the device has zones.
- **Rotary for three-axis GRBL machines** (`rotary_ui`): the page of the device settings and the lines of the way round on the work area, now shared by MillCreator and PenCreator.
- 18 texts in every language (5 new, 13 moved from MillCreator); a new icon (`ban`).

## v1.89.1

- **Quick guide** (F1): two new lines, in English and Polish: nesting by the real outlines and onto new sheets, and the no-go zones and the accelerations of the machine (the time of a job).

## v1.89.0

- **Nesting by the real outlines** (`nest::nest`, Arrange → Nest shapes…, **By the real outlines**, on by default): the parts are packed by their true shapes on a grid of the sheet, the biggest first, at the first place from the top left where they fit, turned in the steps asked for (**Turning**: none, half turns, quarter turns, eighth turns). A small part can go into the hole of a big one, an L into the corner of another; a group is one part. What does not fit stays where it was and is said. The packing by boxes is still there (switch the option off).
- **More sheets:** with **What does not fit goes on new sheets** (for the programs that have tabs) what is left is nested on new sheets, each one a drawing in a new tab with the same layers and material (`EditorHost::can_add_sheets`, `add_sheets`); nothing is lost.
- 10 new texts in every language.

## v1.88.0

- **No-go zones in every program** (`zones`, moved here from LightCreator): rectangles and circles of the work area a tool must never enter, each with a name, a switch and the heights it stands between (`Zone::at_heights`). **`zones::route`** finds the shortest way round the zones (grown by a margin) for a move through the air: a graph of the corners of the zones; `None` when the move starts or ends in a zone or the zones wall it in. `segment_hits_with` checks with a margin (the radius of a bit), `ZoneShape::polygon`, `check_all`.
- `zones_ui::page` (the page of the device settings, the same in all programs) and `zones_ui::paint` (the red areas on the work area).
- 10 new texts in every language (9 of them from LightCreator).

## v1.87.0

- **Leads** (`lead`): a closed cut comes onto its line from the waste side and leaves it the same way, so the mark of the start is not on the part. A lead is a **Line** at an angle or an **Arc** that touches the line; an **Overlap** goes on past the start before the lead out. `lead::plan` gives the points; a lead that would cross the line or reach into another ring is made half or a quarter as big, or left out (`Leads::shrunk`, `dropped`). `lead::good_start` starts a ring that begins at a corner in the middle of its longest piece. `lead::ring_with_overlap`, `lead::walk`.
- `lead_ui::rows`: the rows of a layer's settings for the leads (used by MillCreator for its profiles and LightCreator for its line layers).
- 11 new texts in every language.

## v1.86.0

- **The time of a job with the acceleration of the machine** (`motion`): every move speeds up and slows down at the acceleration of the axes it uses (a slow Z makes plunges longer), a corner is taken at the speed the junction deviation allows, the speeds are planned back from where the machine must stop and forward from where it can get to, and only the next 15 moves are known at once (as GRBL plans them), so a long chain of tiny fast moves is held back. Without the accelerations the time is the length at the feed, as before. A zigzag of short moves takes in grbl-sim about what is planned (16.7 s against 13.9 s planned; length / feed would say 4.3 s).
- **The G-code viewer** times a file for the machine of the program (`gcode_view::parse_with`, `gcode_view_ui::set_machine`): its accelerations and its speed of rapid moves.
- **Read the machine** also shows the accelerations of X, Y, Z (`$120` – `$122`) and the junction deviation (`$11`) (`Suggestion::accel`, `junction`; `Motion::take`), and `device_pages::motion_rows` sets them on a device page.
- 3 new texts in every language.

## v1.85.0

- **The Recording tab** (`recording_ui::tab`): a panel for each camera of the device, named after it, with everything it records (a photo, a video, the time-lapse, the video format, the way of the time-lapse, the folder) and the way its view opens; under them the time-lapse photos with the head moved aside and the long lines sent in parts (they were at the bottom of the Control tab). The camera view keeps only the buttons: a photo, a video, the time-lapse started and stopped.
- **Each camera records on its own** (`camera_rec::Rigs`): one recorder per camera, with its own settings kept with the camera (`CameraSource::rec`; the settings last used are the start of a camera without its own). The camera the view shows gets its pictures from the view; another camera that records reads its own stream. With more than one camera the names of the files have the camera in them (`box-Side_camera-photo-0001.jpg`), and all cameras use the same folder of the run.
- The time-lapse photos aside with several cameras (`Trips::frame_all`): a picture due on any camera stops the job; at the place, every camera whose time-lapse runs takes a new picture.
- `RecSettings`, `LapseMode`, `VideoFormat` are in `base_core::camimg` (still reachable from `camera_rec`); `camera_rec::load_settings` / `store_settings` instead of `RecSettings::load` / `store`; `Recorder::controls` returns whether the settings changed, `Recorder::quick` is the row of buttons.
- 2 new texts in every language; two hints now name the Recording tab.

## v1.84.0

- **Time-lapse photos aside** (`photo_park`, `photo_trip`, the Control tab): during a job each picture of the time-lapse waits until the job can stop, the head goes to a place of the machine (machine coordinates, with "Use the current position"), the machine stands still for a moment (the wait before the photo), the camera takes a picture that came after that, and the head comes back to where the job stopped (the units, the modes, the spindle with its time to come to speed, down to the depth at the feed) and the job goes on. A laser stops at any line (the beam off for the trip); a mill and a plotter only before the first rapid move after a lift, so a picture due on time or after a layer waits for the next lift. A mill may keep its spindle running. The link stops a job for a photo (`Cmd::PhotoStops`, `PhotoArm`, `PhotoWait`, `PhotoContinue`, `Evt::PhotoStop`, `PhotoReady`) only once the controller has done everything and reported standing still, and never twice before the same line.
- **After every lift** (`LapseMode::EveryLift`): a picture each time the tool goes up, with the head moved aside, for the programs whose machines lift a tool.
- **HPGL: the way aside for photos** (`HpglCommands::park`, the HPGL page of the device): the commands that take the pen aside after it is up; it comes back with an absolute move. Empty: the place of the Control tab.
- **Split long lines** (`gcode_split`, the Control tab): long straight cuts are sent as 2 to 256 shorter lines, each at least a given length, so a job can stop sooner and its progress moves evenly. Rapid moves, arcs and unusual lines stay whole; inches and relative moves add up to the same path.
- `Controller::stops_for_photos`: only a controller that says when it stands still (GRBL, Smoothieware) or a plotter the link drives itself (EBB, HPGL) stops for photos; Marlin does not.
- `resume::preamble` and `can_resume` (the way back into a job at a line, used by Start from a line and by the photos), `Modal::step`.
- 18 new texts in every language.

## v1.83.0

- **Style trace** (`style_trace`, `base_ui::editor::EditorStyleTrace`, **Arrange → Style trace…**, also in the right-click menu and in Properties): a picture drawn again as lines in one of 19 styles: squiggle, sawtooth, springs, spiral, waves (with hidden lines), halftone circles / rings / spirals, etching (hatching by tone levels), squares, needles, Truchet tiles, contour lines (marching squares), an adaptive Hilbert curve, weighted Voronoi stippling (dots, circles by tone, dashes, triangles), one line (stippling joined by nearest neighbour and 2-opt), Delaunay triangles or Voronoi cells, line art (Canny edges), evenly spaced flow lines (Jobard–Lefer, along the shapes or a flow field), sketch and scribble. Tone settings (black and white point, gamma, light for dark), a seed for the random styles, a live preview worked out in a thread of its own, the result put on the drawing as one path in the place of the picture. Dots are small closed circles, so every program draws, burns or mills them; the lines are ordered to keep the moves short.
- `EditorHost::line_layer` / `make_line_layer` (the layer a style trace goes on and how it is made to draw lines), `layer_count`, `layer_name`.

## v1.82.1

- The window of the knife library keeps its size: it grew a little on every frame, up to the height of the screen.

## v1.82.0

- **Knife library** (`knife_lib`, `base_ui::knives_ui`): ready-made drag knives (the 30°, 45° and 60° blades and a drag knife in a holder of a CNC machine) and your own ones, each with the offset of its tip, the corners it turns round, the overcut and notes. The window of the library copies a ready-made knife into one of your own, changes and deletes it; `library_row` puts a knife of the library on a device or a layer, `knife_rows` are its values. PenCreator and MillCreator keep the library with their settings and in the backup.
- **HPGL commands of a device** (`plotter::HpglCommands`, `plotter_ui::hpgl_page`): what an HPGL plotter or cutter gets at the start and at the end of the program (`M2`, `M30`), for the pen or the knife down and up, the speed (`VS{speed};`, at most the top speed of the device; empty: never) and the force (`FS{force};`, sent once at the start; 0: never). An old device gets the usual commands.

## v1.81.0

- **Drag knife** (`drag_knife`): `compensate` turns an outline into the path of the axis of a drag knife (the axis ahead of the tip by the offset; a swivel round every corner sharper than `swivel_deg`; the blade turned from the way it pointed after the last cut; a closed outline cut on past its start by `overcut`), `simulate` drags the tip behind a path (the previews and the tests), `nesting` / `inside_first` order the cuts holes first. PenCreator has it as a tool of the device, MillCreator as an operation of a layer.

## v1.80.0

- **Units:** `Units` has centimetres, metres and feet too (`ALL`, five, for showing lengths; `DEVICE`, millimetres and inches, for a machine), with `is_metric`, `symbol`, `mm_per_unit`. `GridPrefs::units` (Settings → Program options → **Units**, `units_ui::display_units_row`; `None` = as the device) is what `EditorHost::units` gives in the programs; `EditorHost::machine_units` is the device's.
- **G-code in the units of the machine** (`gcode_units`): a program written in millimetres turned into one for a machine in inches: G21 → G20, lengths (X Y Z U V W I J K R Q) and feeds divided by 25.4; angles, S, P, T, N and comments kept; GRBL settings untouched, jogs converted.
- **Both units** when the program and the machine are of different systems: `DimStyle::in_units` ("25.4 mm [1.000"]"), `units_ui::fmt_len_both` (the ruler).
- `DimStyle::upright`: the numbers stand upright (ASME) instead of along their lines (ISO, JIS).
- 8 new texts in every language.

## v1.79.0

- **TIFF pictures** (`.tif`, `.tiff`) are read like the other pictures (import, background, drop); `tif` and `tiff` are reserved for plugins.
- **`dims`**: dimensions as on a technical drawing (extension lines, arrows, the number along the line): `dim`, `plan` (the whole, the parts and the distance from the zero when it is in the picture), `box3d` / `box3d_labelled` (the edges of a block in 3D). The previews of the programs show them with their **Dimensions** button; MillCreator also draws its technical drawing and the block of its project setup with them.
- **`widgets::toggle`**: an option as a button, light blue while it is on (the options of the bars of the previews).
- **Dimensions over the drawing** (`editor::dims_button`, next to the toolpaths in every program; `EditorState::show_dims`): `dims::Features` (every outline by itself, round ones as circles), `dims::drawing`, `dims::diameters` ("4 × Ø 6"), `dims::features3d` (on a plane seen in 3D).
- **Ruler:** snaps to nodes, middles of segments and centres of circles and ellipses (marked); a click on a circle or an ellipse shows its radii, on a curve its length and, for an arc, the radius from its centre to the point (`editor::ruler`).
- **Node edit:** a right click on a node or a segment opens the menu of the node bar; **Smooth (G)**; the radius after **Round (R)**.
- **Shift while drawing** keeps the proportions in the picture of the shape being drawn too (a circle with the ellipse tool, a square with the rectangle), not only in the shape made at the end (`editor::keep_square`).
- **`picture_out`**: what egui draws as a picture without a window (a small rasteriser with the fonts of the program), saved as PNG, JPEG or a PDF page (MillCreator's technical drawing).
- **`work_panes::Content::Extra`**: a tab of a program's own.
- 3 new texts in every language.

## v1.78.0

- **Ruler (M):** a new tool (`Tool::Measure`, after the zoom tools): drag or click two points and a line over the drawing shows the length, ΔX, ΔY and the angle; a point near a node takes the node; a click on a straight segment measures it. `EditorState::measure`, `measure_text`. Esc, another tool or the next measurement takes it away.
- **Right click with a tool** is a double Escape: back to the select tool (a line of the pen is finished first); only the select tool has the context menu.
- **Several selected objects** each have a thin dashed frame besides the frame of the selection.
- **Node bar:** the keys are in the names ("Break (B)"); **Open / close** is gone (Break opens, dropping an end on the other closes).
- **A drag whose release was missed** (the button let go outside the window or over another window, or the focus lost while it was held) no longer goes on with the object, slider or colour following the pointer: `window::release_stuck_drag` (through `window_edges`, every frame) ends it, and the editor ends its own drag when the work area is no longer dragged.
- `editor::faded_colour`: the shapes of a layer that is not made, faded towards the work area.
- 6 new texts in every language (also for the menus of the programs: No-go zones…, Layer presets…, Preview G-code, Show no-go zones, Saved positions…).(the ruler).

## v1.77.0

- **Files of LightBurn and MillMage, both ways:** checked against the same drawings saved by LightBurn 2.2 and MillMage 0.9 (`tests/fixtures/interchange`, `tests/interchange.rs`).
  - **Import:** MillMage projects (`.mage`) with their layers; the old PostScript Illustrator files LightBurn writes (`ai`; before, only PDF-compatible ones were read); the pictures of an SVG (`svg::images`, LightBurn puts them there). DXF of both kinds and LightBurn projects were already read.
  - **Export** (*File → Export*, `StdAct::ExportAs`, `editor::Exchange`): *Export DXF…* (AutoCAD 2007, `AC1021`, the tables a strict reader wants, `export::dxf_modern`), *Export DXF R12 (legacy)…* (`export::dxf`), *Export Adobe Illustrator…* (`ai::write`), *Export LightBurn project…* (`.lbrn2`, or `.lbrn` when the file is named so) and *Export MillMage project…* (`lightburn::write`; paths keep their curves, pictures are kept). *Export SVG…* keeps the pictures now; *Export selection as DXF…* writes the current kind.
  - *File → Open…* of an SVG, PDF or Illustrator file goes through `svg::read_scene` (by content, with the pictures of an SVG), so an `.ai` of LightBurn opens too.
  - The settings of the layers go into a LightBurn project when the program knows them (`EditorHost::lightburn_cut`; LightCreator gives the mode, power, speed, passes and interval).
  - **Fixed:** a LightBurn path closed by a curve into its first point lost the handle of that curve (an ellipse came back slightly flattened at its start).
  - `lightburn::EXTENSIONS` (`lbrn2`, `lbrn`, `mage`) for the file windows of the programs; `mage` is reserved for plugins; `EditorHost::export_stem` names the exported file.
- 7 new texts in every language.

## v1.76.0

- **Auto levels work on a real photo:** they stretched the range from the darkest to the lightest pixel, and nearly every photo has a pixel of pure black and one of pure white, so nothing changed. Now the outer 0.5 % of the pixels on each side are left out (`image::auto_range`). The checkbox moved from Tone to **Levels**: while it is on, the two sliders of the range are locked and show the range found in the picture, and the range chosen by hand is not used.
- 6 new texts in every language (also for the menus of the programs: No-go zones…, Layer presets…, Preview G-code, Show no-go zones, Saved positions…).

## v1.75.0

- **The colour of the work area in the previews of a job:** `widgets::area_colour` (the label, a colour button and **Automatic** while a colour of one's own is set) and `GridPrefs::preview_color` (kept with the view settings; `None` is the colour of the drawing, `preview_fill`). LightCreator shows it as *Work area colour*, MillCreator as *Material colour* (the block in the 3D view) and PenCreator as *Paper colour*. BaseCreator has no preview of a job: the colour of its page is in the view options, as before.
- 4 new texts in every language.

## v1.74.0

- **One window for adding a device** (`add_device_ui`), as LightCreator had it: the name, the controller, the connection (its type, the port with Refresh or the host and its TCP port), **Read from device** (the button says how the read went), the rows of the machine (the program's own), an optional camera with a test, **Worth checking**, and **Add device**, **More settings…**, **I have no device** and **Cancel**. MillCreator and PenCreator use it too (they opened the whole device window).
- 18 texts moved here from LightCreator with its translations; two reminders of the first test for a milling machine and a plotter.

## v1.73.0

- **Keys of the node tool:** D deletes the selected nodes, I inserts a node, L makes the segment a line, S a curve, C makes the nodes corners, R rounds them (with the radius of the bar), B breaks the path at the node (a closed path opens there, an open one is cut in two; also a new **Break** button). In the node tool these letters come before the tools that have them (I, L, S, R). The tooltips of the buttons show the keys.
- **A node dropped onto another joins them:** the end of a path on its other end closes the path, a node on its neighbour merges with it, an end on the end of another path makes one path of the two.
- **Width and height** in the Properties have arrows of their direction before W and H.
- **Fit all objects on the zoom bar:** `zoom_bar::overlay_with` adds a fourth button for the previews of a job (they had their own fit buttons in their title line).

## v1.72.1

- **The secondary grid only close up:** when it is switched on, it is drawn only at a zoom of more than 200 % (further away its lines filled the sheet). The tooltip of its button and the view options say so.

## v1.72.0

- **One camera view for every program** (`camera_view`): the three ways of showing it (a window of its own with the bar of the main window, a tab of the side panel, a tab of the work area) with their buttons and their numbers as LightCreator kept them, the picture that zooms (the wheel and the zoom bar, up to 8×), moves and shows itself whole on a double click, the window that keeps its place and is cut to its picture when let go, and keeping the way with the device and each camera. LightCreator's view moved here; MillCreator and PenCreator get the same view (they showed only the picture in a tab).
- Texts: **Separate window**, **Side tab** and **Camera view** in 30 languages (LightCreator's translations).

## v1.71.5

- **Windows of their own look like the main window:** a tab taken out into a window of its own (the preview, the camera of MillCreator and PenCreator…) has no frame of the system any more (so no rounded corners on macOS), but the same flat bar across the top as the main window, with the icon, the title and the minimise, maximise and close buttons, and it is resized by its edges. Close puts the tab back, as before. `window::own_window` and `own_window_builder` are for the programs' own windows too (the camera view of LightCreator); `PaneHost::window_logo` gives the icon.

## v1.71.4

- **One zoom bar for every picture:** zoom in, zoom out and the whole picture, with the zoom (`×1.5`), on a small bar in the lower left corner of the picture, as in the image import window: now also in the trace window (the buttons were in its column of settings) and in the G-code viewer (it had a **Reset view** button in its toolbar). `zoom_bar::overlay` is for the programs' own previews too.

## v1.71.3

- **Paste a picture:** Ctrl/Cmd+V or **Edit → Paste** with a picture in the clipboard of the system (a screenshot, a picture copied in a browser or a graphics program) opens the usual import window with it. Shapes copied in the program are still pasted as shapes, unless a picture was copied after them.
- Ctrl+V over the drawing pastes the copied shapes on Windows and Linux too: the window system hands the key over as a paste, which the drawing did not take.

## v1.71.2

- **Import and adjust an image:** the picture zooms and moves as in the trace window: the wheel zooms about the pointer, a drag moves it, a double click shows it whole, and the buttons in its corner zoom in, zoom out and show the whole picture (`PictureView`, shared by both windows).

## v1.71.1

- **The list of fonts of a text:** with the list open, the up and down arrows go through it and change the font of the text at once, and the list scrolls to the font; the list shows ten fonts at a time.

## v1.71.0

- **grblHAL and FluidNC:** the start-up line of grblHAL (`GrblHAL 1.1f …`) is known, so a job no longer waits 2.5 s after the reset of the connection (FluidNC's `Grbl 3.7 [FluidNC …]` was known already). `$I` of grblHAL is read whole: `[NEWOPT:…]` (what it can do besides GRBL 1.1, `FirmwareInfo::extensions`), `[FIRMWARE:grblHAL]`, `[AXS:…]`, `[BOARD:…]`, `[DRIVER:…]`; grblHAL is recognised by them even when the version line does not name it.
- Once grblHAL is recognised it is asked once for its complete status report (`0x87`), so the work offset and the overrides are known at once instead of after a few reports.
- The extra fields of grblHAL's report: homed since it started (`H:`) and the tool in the spindle (`T:`); the Control tab shows **Not homed** and **Tool n**. Its `Tool` state counts as working, so a tool change is not reported as a controller that stopped answering.
- `FirmwareInfo` and `grbl_status::Report` have new fields: struct literals in the programs need `..Default::default()`.


- **The image import window keeps its size:** in Polish (and other languages with longer words) the row of the rotate and flip buttons was wider than its column, and the window grew a little every frame up to the width of the screen. The columns of the import and trace windows now have fixed places, and the row breaks into two lines when it has to.

## v1.69.6

- **The system clipboard:** BaseCreator was built without it, so nothing could be pasted from another program and nothing copied into one. The programs on this base need the `clipboard` feature of eframe too.
- The address of a camera: what is pasted loses the line breaks and spaces around it, and an empty one asks for an address (`camera_feed::address_field`, `lacks_address`).

## v1.69.5

- A camera of the computer opens on macOS: the library throws an exception out of some formats, not always the same ones, so each try is guarded and smaller sizes follow.

## v1.69.4

- **Edit → Copy and Paste** of the menu work in a text field; they copied and pasted shapes of the drawing.
- The status line can be copied.

## v1.69.3

- The window of the control devices has two lists, what is available in the system and what is configured, with arrows between them, and a choice of the default device with *No default device*. A device taken off the list keeps its keys in case it comes back.
- **One page of the cameras** of a device and one test window (`camera_feed::camera_page`, `CamTest`), which LightCreator had to itself.
- **Messages can be copied:** `widgets::message`, selectable and with Copy on the right button.
- **macOS:** a connection or a camera on the local network that the system refuses now says where to allow the program.

## v1.69.2

- The window of the control devices fits on the screen.

## v1.69.1

- The window of the control devices: the keys of a device stand on one line.

## v1.69.0

- For the USB keyboards and pads of LightCreator, MillCreator and PenCreator: the definitions, the keys and the logic of a press (`base_core::control_devices`), reading the pads with `gilrs`, moves that last while a key is held, the windows of the settings (`base_ui::control_devices_ui`) and a submenu of the Machine menu. BaseCreator has no machine: it changes nothing there, but building it on Linux now needs `libudev-dev`.

## v1.68.0

- **New colour schemes:** Superman, Batman, and Joker in a dark and a light version, in the menu and on the start screen, 18 in all.

## v1.67.2

- **Start** is the word *Start* in every language, on the Start screen and in the text on a path.

## v1.67.1

- **Polish names:** the Start screen says *Start* (it said *Początek*), and *Export* in the File menu is *Eksportuj*, like *Importuj*. `tool_check::check_polish_names` keeps Start, Export, Import and Opacity the same in every program.
- For layer presets in the backups of LightCreator, MillCreator and PenCreator: `layer_presets_ui::backup_pair` and `Library::replace_text`. BaseCreator has no layer presets.

## v1.67.0

- **One quick guide:** the sections on the window, drawing, import, the gallery, the machine and the keys are in `base_ui::guide`, in English and Polish, and every program adds its own sections around them. BaseCreator's guide now explains node editing, rounding corners, locked objects, text and the clipart gallery.

## v1.66.0

- The window of the picture under the drawing closes its corner handles with it.
- For LightCreator's move to the shared overlay: hooks for corners kept with the device (`overlay_calibration`, `overlay_changed`), for the choice of a camera in the window (`overlay_camera_ui`, `overlay_is_camera`, `overlay_can_start_camera`), and `Background::data`.

## v1.65.3

- **Fix:** symbols that no font of the programs has showed as empty boxes: the delete, rename and confirm buttons of layer presets, the delete button of saved positions and of the rows of a CSV file, and the mark in front of the explanation of an alarm or error in the console. egui 0.37 ships its symbols only on request. They now use characters of the fonts and the icons of the programs.
- `tool_check::check_symbols` looks at every character in the string literals of a program against its fonts.

## v1.65.2

- **Negative image** is in Properties of a selected picture in every program (it was there only in LightCreator; the import and adjust window has had it everywhere). It can be undone and it does not change a locked picture. The tip no longer speaks of engraving, because a plotter draws and BaseCreator only keeps the picture.
- The text of the *Load preset* button is in the shared table, for LightCreator's new layer presets.

## v1.65.1

- **F1** opens the quick guide in every program: a function key now works alone in `menu::shortcut_act` (the menu showed F1, but only LightCreator had the key).
- The texts of the check of the program are in the shared table, so LightCreator shows them translated too.
- `tool_check::check_windows` presses F1 and Ctrl+P, and `check_guide_paths` takes the language of the guide, so the Polish guides are checked against the Polish menus.
- **Fix:** a job sent right after the check mode ends is no longer lost. Leaving check mode restarts GRBL, and the link now waits for the banner as it does after a stop. With *Check the program before every run* the job could hang at 0 lines. A simulator test covers it; it failed on CI before this fix.

## v1.65.0

- Printing is shared: `base_core::print` (the PDF, from shapes and the look of their layers) and `base_ui::print_ui` (the window). BaseCreator has **File → Print…** now.
- The quick guide in BaseCreator (Help, F1). `tool_check::check_guide_paths`: every `Menu > Entry` a guide names must exist in the menus of the program.
- `menu::machine_menu`: the same Machine menu, in the same order, in every program with a machine. `ser2net_ui` is shared too.
- `tools_ui::diagnostics_view` works from plain data, so a program that does not use `Machine` can have the window; `export_diagnostics` can be called on its own.
- The picture under the drawing is a camera overlay where the program has a camera: the live picture, reference points kept with the device, flip and rotate. It is saved with the project, in the `overlay` section that LightCreator already wrote (`base_core::overlay_data`), so a project brings its picture along to any program.
- **Fix:** a stop during a check run no longer turns the check mode of GRBL on again. The stop itself ends it (checked in the simulator), and the `$C` sent after it would have kept the next job from moving.
- `tool_check::check_windows`: the windows a program has of its own, opened through its menus.

## v1.64.1

- Esc closes the question when a tab is closed and the G-code view again, and cancels picking a place on the work area (it was taken by the keys of the editor in v1.64.0).

## v1.64.0

The audit of the tools of all the programs: the same things now work the same way in BaseCreator, MillCreator, PenCreator and LightCreator.

- **Polygon and spiral:** the small window with the number of sides or turns was in LightCreator only, so these shapes could not be changed elsewhere. It is in the editor now, and a change also applies to the shape drawn last.
- **Keys:** Space holds the hand, the arrows move the selection (Shift: 10 mm), a tool's letter also ends a line being drawn and opens the window of the polygon or spiral, and Esc clears the chosen nodes first in node editing.
- **Union, Intersection, Subtract and Exclusive or** are buttons of the tool palette in every program.
- The lock on a locked shape is the same icon everywhere. Menu and window texts that were English in some programs (*Arrange*, *Save G-code*) are translated.
- New: `editor::{hold_space, plain_keys}`, `tool_check` (feature `tool-checks`: a check of every tool through the real window, run by every program); `tool_palette` has no `between` any more.

## v1.63.0

- **The text tool works in BaseCreator, MillCreator and PenCreator:** a click with **Text (T)** did nothing there. It puts a text on the page and the Properties tab opens with the field to type in, the font, size, style, spacing and alignment, and **Convert to curves**. It is one shared code now, also for LightCreator.
- New: `editor::text_ui`, `EditorHost::show_properties_tab`; `EditorHost::place_text` works by default.

## v1.62.0

For the programs with a machine; in BaseCreator only *View options* changes.

- **The console remembers your commands:** the Up and Down keys in its field go through what you sent from the console, and only that; what you were typing comes back at the end.
- **Your commands have a colour of their own**, so they stand out from what the program sends.
- *Settings → View options…* has a new **G-code console** part: the font size and the colours. The default look of the other lines is as before.
- BaseCreator's *View options* no longer shows the switches about G-code.
- `ConsoleState::show` takes a `&ConsoleLook` (from `GridPrefs::console`); new: `Dir::User`, `EditorHost::has_machine`.

## v1.61.0

This release also brings what is below under v1.60.1 and v1.60.0: the same file formats in every program, a wiki and package managers.

- **Festive icons:** around Christmas, the New Year, Halloween and Easter the program wears an icon of the holiday, as the other programs do. The festive colour schemes were there already.
- **A plugin that changes G-code cannot be installed here**, as there is no G-code: the official list says *Not for this program* and a `.zip` is refused. One that another program installed in the shared folder does nothing here and is not offered for updates. New: `Registry::refuse_gcode`, `plugins::WITHOUT_GCODE`, `Entry::refused_by`, `Index::updates_for`.

## v1.60.1

**A wiki and package managers.**

- The program has its own [wiki](https://github.com/michalsarna/baseCreator/wiki), in English and Polish.
- Install it with Homebrew (`brew install --cask michalsarna/tap/basecreator`) or Scoop (`scoop install basecreator`, after `scoop bucket add creator https://github.com/michalsarna/scoop-bucket`). It has been submitted to winget, and an AUR package is prepared.

## v1.60.0

**The same file formats in every program.** LightCreator, MillCreator, PenCreator and BaseCreator now have one list in *File → Import* and *File → Export*; it comes from `standard_menus`, so a program cannot miss one.

- *Import:* image, SVG (`Ctrl+I`), Adobe Illustrator / PDF, DXF, LightBurn project, UGS design. New in BaseCreator: SVG, Illustrator / PDF and UGS. Importing an SVG or a PDF adds its paths to the drawing that is open, on the layer of their colour, and can be undone; *Open…* still makes a new tab. A file with Illustrator layers asks whether to go by colour or by those layers.
- *Export:* SVG and PLT / DXF of the whole drawing, and the selection as SVG or DXF. New: HPGL (`.plt`), one pen per layer.
- What belongs to one program stays there: the 3D model and the relief STL in MillCreator, G-code in the programs with a machine.
- `MenuParts`: `import_svg`, `import_ai`, `import_dxf`, `import_lightburn`, `import_ugsd`, `export_svg`, `export_cam`, `import_extra`, `export_first`, `export_extra` in place of `import` and `export`. New: `base_core::svg::{into_scene, read_drawing}`, `base_core::export::{hpgl, pictures_in}`, `EditorImages::import_drawing_path`, `EditorShapeOps::{export_drawing_svg, export_drawing_cam}`.

## v1.59.0

The first release of BaseCreator: a drawing program with nothing of a machine, for macOS, Windows and Linux.

- Draw and edit: shapes, nodes, Bézier lines, text, grouping, aligning, boolean operations, offset, rounded corners, pictures and tracing, the clipart gallery.
- **Project files `.cre` shared with LightCreator, MillCreator and PenCreator:** a project made in one of them opens here, and what belongs to that program stays in the file after saving here.
- **A page in place of a work area:** *File → Page setup…* has the usual sheets, a size of your own, portrait and landscape, mm or inches. Every drawing keeps its page.
- Layers are groups with a name and a colour, and can be hidden.
- Import SVG, PDF, Illustrator, DXF, LightBurn, PNG and JPEG; export the drawing or the selection as SVG or DXF. Pictures are not exported.
- Plugins from the official list: generators and importers work; plugins with G-code postprocessors can be installed, but do nothing here, as there is no G-code.
- *Help → Check for updates…* and a check at the start, which can be switched off in *Settings → Program options…*.
## v1.70.0

- **Plotters that do not speak G-code:** the AxiDraw and the EggBot (EiBotBoard, EBB) and HPGL plotters and cutters on a serial port. The programs make G-code as for a GRBL; the link turns every line into the plotter's own commands (`plotter::Translator`), so the buttons, the progress, the pauses at a pen change, the hold and the stop work the same way.
  - EBB: one command at a time, each answered with `OK`; the motors of the AxiDraw are mixed (X + Y, X − Y), 80 steps per mm, the pen heights in percent (`SC,4`, `SC,5`), at most 24 steps a millisecond. The EggBot's motor 1 is the pen arm (Y) and motor 2 the egg (X), as evil-mad's plotink sends them. The board's `OK` means a move is queued, so before a pause the link asks it (`QM`) until its motors stand. A stop drops the board's queue (`ES`), lifts the pen and reads where the motors are (`QS`).
  - HPGL: absolute plotter units (40 per mm), `PU`/`PD`/`PA`, the speed with `VS`; the port's flow control (RTS/CTS or XON/XOFF) keeps the plotter's buffer from overflowing; a plotter that takes nothing for 20 s is reported once.
  - Offered as `GrblVersion::PLOTTERS` (after `ALL`, which stays the same for the laser and the milling machine); the settings are `Connection::plotter` and `plotter_ui::settings_rows`.
  - A plotter is never asked for `$I`, `$$` or `$G`, a check run is skipped (it would draw), jogs are plain moves.
  - Not tried on a real AxiDraw or HPGL plotter yet: only against stand-ins in the tests.

## v1.69.7

- **The image import window keeps its size:** in Polish (and other languages with longer words) the row of the rotate and flip buttons was wider than its column, and the window grew a little every frame up to the width of the screen. The columns of the import and trace windows now have fixed places, and the row breaks into two lines when it has to.

## v1.69.6

- **The system clipboard:** BaseCreator was built without it, so nothing could be pasted from another program and nothing copied into one. The programs on this base need the `clipboard` feature of eframe too.
- The address of a camera: what is pasted loses the line breaks and spaces around it, and an empty one asks for an address (`camera_feed::address_field`, `lacks_address`).

## v1.69.5

- A camera of the computer opens on macOS: the library throws an exception out of some formats, not always the same ones, so each try is guarded and smaller sizes follow.

## v1.69.4

- **Edit → Copy and Paste** of the menu work in a text field; they copied and pasted shapes of the drawing.
- The status line can be copied.

## v1.69.3

- The window of the control devices has two lists, what is available in the system and what is configured, with arrows between them, and a choice of the default device with *No default device*. A device taken off the list keeps its keys in case it comes back.
- **One page of the cameras** of a device and one test window (`camera_feed::camera_page`, `CamTest`), which LightCreator had to itself.
- **Messages can be copied:** `widgets::message`, selectable and with Copy on the right button.
- **macOS:** a connection or a camera on the local network that the system refuses now says where to allow the program.

## v1.69.2

- The window of the control devices fits on the screen.

## v1.69.1

- The window of the control devices: the keys of a device stand on one line.

## v1.69.0

- For the USB keyboards and pads of LightCreator, MillCreator and PenCreator: the definitions, the keys and the logic of a press (`base_core::control_devices`), reading the pads with `gilrs`, moves that last while a key is held, the windows of the settings (`base_ui::control_devices_ui`) and a submenu of the Machine menu. BaseCreator has no machine: it changes nothing there, but building it on Linux now needs `libudev-dev`.

## v1.68.0

- **New colour schemes:** Superman, Batman, and Joker in a dark and a light version, in the menu and on the start screen, 18 in all.

## v1.67.2

- **Start** is the word *Start* in every language, on the Start screen and in the text on a path.

## v1.67.1

- **Polish names:** the Start screen says *Start* (it said *Początek*), and *Export* in the File menu is *Eksportuj*, like *Importuj*. `tool_check::check_polish_names` keeps Start, Export, Import and Opacity the same in every program.
- For layer presets in the backups of LightCreator, MillCreator and PenCreator: `layer_presets_ui::backup_pair` and `Library::replace_text`. BaseCreator has no layer presets.

## v1.67.0

- **One quick guide:** the sections on the window, drawing, import, the gallery, the machine and the keys are in `base_ui::guide`, in English and Polish, and every program adds its own sections around them. BaseCreator's guide now explains node editing, rounding corners, locked objects, text and the clipart gallery.

## v1.66.0

- The window of the picture under the drawing closes its corner handles with it.
- For LightCreator's move to the shared overlay: hooks for corners kept with the device (`overlay_calibration`, `overlay_changed`), for the choice of a camera in the window (`overlay_camera_ui`, `overlay_is_camera`, `overlay_can_start_camera`), and `Background::data`.

## v1.65.3

- **Fix:** symbols that no font of the programs has showed as empty boxes: the delete, rename and confirm buttons of layer presets, the delete button of saved positions and of the rows of a CSV file, and the mark in front of the explanation of an alarm or error in the console. egui 0.37 ships its symbols only on request. They now use characters of the fonts and the icons of the programs.
- `tool_check::check_symbols` looks at every character in the string literals of a program against its fonts.

## v1.65.2

- **Negative image** is in Properties of a selected picture in every program (it was there only in LightCreator; the import and adjust window has had it everywhere). It can be undone and it does not change a locked picture. The tip no longer speaks of engraving, because a plotter draws and BaseCreator only keeps the picture.
- The text of the *Load preset* button is in the shared table, for LightCreator's new layer presets.

## v1.65.1

- **F1** opens the quick guide in every program: a function key now works alone in `menu::shortcut_act` (the menu showed F1, but only LightCreator had the key).
- The texts of the check of the program are in the shared table, so LightCreator shows them translated too.
- `tool_check::check_windows` presses F1 and Ctrl+P, and `check_guide_paths` takes the language of the guide, so the Polish guides are checked against the Polish menus.
- **Fix:** a job sent right after the check mode ends is no longer lost. Leaving check mode restarts GRBL, and the link now waits for the banner as it does after a stop. With *Check the program before every run* the job could hang at 0 lines. A simulator test covers it; it failed on CI before this fix.

## v1.65.0

- Printing is shared: `base_core::print` (the PDF, from shapes and the look of their layers) and `base_ui::print_ui` (the window). BaseCreator has **File → Print…** now.
- The quick guide in BaseCreator (Help, F1). `tool_check::check_guide_paths`: every `Menu > Entry` a guide names must exist in the menus of the program.
- `menu::machine_menu`: the same Machine menu, in the same order, in every program with a machine. `ser2net_ui` is shared too.
- `tools_ui::diagnostics_view` works from plain data, so a program that does not use `Machine` can have the window; `export_diagnostics` can be called on its own.
- The picture under the drawing is a camera overlay where the program has a camera: the live picture, reference points kept with the device, flip and rotate. It is saved with the project, in the `overlay` section that LightCreator already wrote (`base_core::overlay_data`), so a project brings its picture along to any program.
- **Fix:** a stop during a check run no longer turns the check mode of GRBL on again. The stop itself ends it (checked in the simulator), and the `$C` sent after it would have kept the next job from moving.
- `tool_check::check_windows`: the windows a program has of its own, opened through its menus.

## v1.64.1

- Esc closes the question when a tab is closed and the G-code view again, and cancels picking a place on the work area (it was taken by the keys of the editor in v1.64.0).

## v1.64.0

The audit of the tools of all the programs: the same things now work the same way in BaseCreator, MillCreator, PenCreator and LightCreator.

- **Polygon and spiral:** the small window with the number of sides or turns was in LightCreator only, so these shapes could not be changed elsewhere. It is in the editor now, and a change also applies to the shape drawn last.
- **Keys:** Space holds the hand, the arrows move the selection (Shift: 10 mm), a tool's letter also ends a line being drawn and opens the window of the polygon or spiral, and Esc clears the chosen nodes first in node editing.
- **Union, Intersection, Subtract and Exclusive or** are buttons of the tool palette in every program.
- The lock on a locked shape is the same icon everywhere. Menu and window texts that were English in some programs (*Arrange*, *Save G-code*) are translated.
- New: `editor::{hold_space, plain_keys}`, `tool_check` (feature `tool-checks`: a check of every tool through the real window, run by every program); `tool_palette` has no `between` any more.

## v1.63.0

- **The text tool works in BaseCreator, MillCreator and PenCreator:** a click with **Text (T)** did nothing there. It puts a text on the page and the Properties tab opens with the field to type in, the font, size, style, spacing and alignment, and **Convert to curves**. It is one shared code now, also for LightCreator.
- New: `editor::text_ui`, `EditorHost::show_properties_tab`; `EditorHost::place_text` works by default.

## v1.62.0

For the programs with a machine; in BaseCreator only *View options* changes.

- **The console remembers your commands:** the Up and Down keys in its field go through what you sent from the console, and only that; what you were typing comes back at the end.
- **Your commands have a colour of their own**, so they stand out from what the program sends.
- *Settings → View options…* has a new **G-code console** part: the font size and the colours. The default look of the other lines is as before.
- BaseCreator's *View options* no longer shows the switches about G-code.
- `ConsoleState::show` takes a `&ConsoleLook` (from `GridPrefs::console`); new: `Dir::User`, `EditorHost::has_machine`.

## v1.61.0

This release also brings what is below under v1.60.1 and v1.60.0: the same file formats in every program, a wiki and package managers.

- **Festive icons:** around Christmas, the New Year, Halloween and Easter the program wears an icon of the holiday, as the other programs do. The festive colour schemes were there already.
- **A plugin that changes G-code cannot be installed here**, as there is no G-code: the official list says *Not for this program* and a `.zip` is refused. One that another program installed in the shared folder does nothing here and is not offered for updates. New: `Registry::refuse_gcode`, `plugins::WITHOUT_GCODE`, `Entry::refused_by`, `Index::updates_for`.

## v1.60.1

**A wiki and package managers.**

- The program has its own [wiki](https://github.com/michalsarna/baseCreator/wiki), in English and Polish.
- Install it with Homebrew (`brew install --cask michalsarna/tap/basecreator`) or Scoop (`scoop install basecreator`, after `scoop bucket add creator https://github.com/michalsarna/scoop-bucket`). It has been submitted to winget, and an AUR package is prepared.

## v1.60.0

**The same file formats in every program.** LightCreator, MillCreator, PenCreator and BaseCreator now have one list in *File → Import* and *File → Export*; it comes from `standard_menus`, so a program cannot miss one.

- *Import:* image, SVG (`Ctrl+I`), Adobe Illustrator / PDF, DXF, LightBurn project, UGS design. New in BaseCreator: SVG, Illustrator / PDF and UGS. Importing an SVG or a PDF adds its paths to the drawing that is open, on the layer of their colour, and can be undone; *Open…* still makes a new tab. A file with Illustrator layers asks whether to go by colour or by those layers.
- *Export:* SVG and PLT / DXF of the whole drawing, and the selection as SVG or DXF. New: HPGL (`.plt`), one pen per layer.
- What belongs to one program stays there: the 3D model and the relief STL in MillCreator, G-code in the programs with a machine.
- `MenuParts`: `import_svg`, `import_ai`, `import_dxf`, `import_lightburn`, `import_ugsd`, `export_svg`, `export_cam`, `import_extra`, `export_first`, `export_extra` in place of `import` and `export`. New: `base_core::svg::{into_scene, read_drawing}`, `base_core::export::{hpgl, pictures_in}`, `EditorImages::import_drawing_path`, `EditorShapeOps::{export_drawing_svg, export_drawing_cam}`.

## v1.59.0

The first release of BaseCreator: a drawing program with nothing of a machine, for macOS, Windows and Linux.

- Draw and edit: shapes, nodes, Bézier lines, text, grouping, aligning, boolean operations, offset, rounded corners, pictures and tracing, the clipart gallery.
- **Project files `.cre` shared with LightCreator, MillCreator and PenCreator:** a project made in one of them opens here, and what belongs to that program stays in the file after saving here.
- **A page in place of a work area:** *File → Page setup…* has the usual sheets, a size of your own, portrait and landscape, mm or inches. Every drawing keeps its page.
- Layers are groups with a name and a colour, and can be hidden.
- Import SVG, PDF, Illustrator, DXF, LightBurn, PNG and JPEG; export the drawing or the selection as SVG or DXF. Pictures are not exported.
- Plugins from the official list: generators and importers work; plugins with G-code postprocessors can be installed, but do nothing here, as there is no G-code.
- *Help → Check for updates…* and a check at the start, which can be switched off in *Settings → Program options…*.
- 30 languages, colour schemes, tabs and panes, automatic saving and backups, as in the other programs.

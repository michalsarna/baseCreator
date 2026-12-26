🌐 **English** · [Polski](Narzedzia-projektowe) · [简体中文](Design-Tools-ZH) · [한국어](Design-Tools-KO)

# Design Tools

BaseCreator edits shapes with the same tools as LightCreator, MillCreator and PenCreator. The keys are on [Keyboard Shortcuts](Keyboard-Shortcuts), the menus on [Menus](Menus).

## Drawing

The palette at the left has **Select (V)**, **Node edit (N)**, **Rectangle (R)**, **Ellipse (E)**, **Triangle (Y)**, **Star (S)**, **Polygon (G)**, **Heart (K)**, **Spiral (I)**, **Line (L)**, **Polyline / pen (P)**, **Text (T)**, **Pan (H)**, **Zoom in (Z)**, **Zoom out (X)** and **Ruler (M)**. The tools that insert objects are also in the **Insert** menu, with **Generate shape…** (the generators of plugins) and **Online clipart…**.

## Text

Choose **Text (T)** and click on the work area: a cursor blinks there, and what you type appears where it stands, with the keys of a text field (arrows, Shift to select, copy and paste, Enter for a new line). The **Properties** tab opens beside it with the font, the size, bold and italic, the letter and line spacing, the arc and the alignment; the text can be changed there too. A click between the letters moves the cursor and a drag over them selects them. When the last letter is taken away, the cursor waits for new ones; a text left without letters goes when you choose another tool. *Esc* ends the typing, and a double click on a text with the select tool opens it again. **Convert to curves** turns the text into shapes whose nodes can be edited. A new text takes the settings of the text changed last. A right click on a text offers **Split into lines**, **Split into words** and **Split into letters**: each line, word or letter becomes a text of its own in the same place, with the same font, layer and group (spaces and line ends are left out; the letters of a bent text follow its arc). **Bold** and **Italic** work in every font: one without a bold or an italic face of its own (Arial Black, for example) gets its letters made thicker or slanted, as in other programs.

## Editing

* **Right mouse button** on a shape opens its menu: copying, grouping, locking, flips and quarter turns, the submenus **Arrange** and **Shape operations**, and for a picture **Adjust image…** and **Trace image…**. The entries that do not fit the selection are grey.
* **Esc twice** (within half a second) goes back to **Select (V)**.
* **Undo** keeps up to 100 steps for each drawing.

## Shape operations

**Union**, **Intersection**, **Subtract** and **Exclusive or** combine closed shapes. **Offset shape…** makes a larger or smaller outline, **Round corners…** rounds them, **Convert to curves** puts curves in place of lines, and **Convert to path** makes a path of a rectangle or a star so that its nodes can be edited.

## Arranging and copying

All of these are in the **Arrange** menu:

* **Auto-join paths…** joins open paths whose ends are nearer than a tolerance; **Close path with tolerance…** closes the ones whose two ends are that near. **Dogbone / T-bone corners…** adds a notch to sharp corners, for shapes that will be milled.
* **Grid array…** copies in rows and columns. **Circular array…** puts copies round the middle of the selection. At most 2000 copies are made.
* **Copy along path…**: select the shapes, then the path **last**. **Text on path…**: select the text, then the path last; afterwards they are outlines, not text.
* **Trim by shape…**: select the lines, then a closed shape **last**. **Remove duplicates** deletes shapes with the same outline on the same layer. **Break apart** makes one shape of every outline. **Simplify…** takes away the points within a tolerance of the line.
* **Serial text…**: a text is copied with its `{n}` counted up or, with a CSV file, once for every row. **Barcode / QR code…** puts a code on the layer in use as outlines.
* **Nest shapes…** packs the selected shapes in rows by their boxes, not their outlines. **Measure…** shows the size, position, area and length of the selection and, for two shapes, the distances between them.
* **Bend into an arc**: anything can be bent into an arch or a smile, from a slight bend to a full circle: a text, a shape, a picture, a group or several objects together. Drag the **round handle under the selection** up (arch) or down (smile): the work area shows the result and the angle, *Shift* goes in steps of 15°, *Esc* leaves everything as it was, and a double click on the handle makes it straight. The same arc is set with the slider in *Properties → Arc* (0° is straight), or by the angle or the radius in **Bend into an arc…** (*Arrange* menu, right bar, right-click menu). The line in the middle keeps its length. A text selected alone **stays a text**: its words, font and arc can be changed later. Other objects are bent together as one piece and become curves (a picture stays a picture), but the project keeps what they were: the arc can be changed at any time, also after moving, turning or saving, and 0° brings the original objects back. After the nodes of a bent shape are edited, or a bent picture is, that becomes the new original. Locked objects and nesting areas are left out. An older version shows a bent text straight, and keeps the other objects as bent. The **handle at the right of the selection** bends it left or right as well. Both arcs are there together, each with its own angle (↕ and ↔ in *Properties*, two rows in the window), and changing one leaves the other as it is; a double click on a handle takes away its own arc. The handles turn with a turned text, so each is dragged the way it points.
* **Round corners**: the round handle inside a corner of a selected shape rounds its corners as you drag it (*Shift*: steps of 1 mm, *Esc* leaves it as it was, a double click makes the corners sharp). *Properties → Round corners* has the radius for one shape, several, groups and texts, and **Round corners…** (*Shape operations* on the right button) opens it in a window. Corners between curves are rounded too, as in letters and hearts. The radius can be changed later, together with an arc or without one, and 0 brings back what was there before: a rectangle, a text. Too large a radius is limited to what fits; with two straight lines selected the window joins them with an arc. The node tool rounds only the selected corners (*R*), for good.
* **Groups in groups**: *Arrange → Group* (Ctrl+G) also groups groups, up to 30 one in another, and **Ungroup** (Ctrl+Shift+G / Ctrl+U) takes apart only the group made last: what was grouped before it stays grouped. When a group is selected or made, the right panel goes to the tab **Groups** with the tree of its groups; when it is deselected, the tab that was shown before comes back (another tab chosen meanwhile stays). A click on a group or an object there selects only that one on the work area, where it can be moved, turned and changed although it lies in a group; Ctrl or Shift adds to the selection, and a click on the arrow folds a group. A double click on a group (or the pencil) gives it a name. *Ungroup* with a single object picked in the tree takes it out of the group it lies in.
* **Nesting areas**: a right click on a rectangle → **Make nesting area** turns it into a place to nest shapes in. It is drawn dashed in green with its number (*Nesting area 1*, *2*… in the order they were made) and is never burned, milled or plotted, framed, exported or printed. Select shapes and press **Nest into the area** at the bottom of the right bar (also in *Arrange* and the right-click menu): as many as fit go into the area by their real outlines, around what already lies there, at the *Distance* of **Nest shapes…**. When more of them fit so, they are turned left or right by any angle; *Turning* in **Nest shapes…** can limit that to quarter turns or none (a material with a grain). What does not fit stays where it was, selected. With several areas a window asks which one to fill (the area under the mouse stands out), unless the area is selected together with the shapes. **Back to a rectangle** in the same right-click menu makes it a plain rectangle again.

## Pictures

**File → Import → Import image…**, or dropping a picture on the window, opens the import dialog. **Adjust image…** changes a picture on the page, and **Trace image…** turns its dark or light areas into outlines. Pictures have no outlines of their own, so export leaves them out until they are traced.

**Edit image…** (in the Arrange menu, the menu of the right mouse button, and the orange button of the **Picture styles** tab) opens the photo editor of the selected picture: a **brush**, an **eraser** (it paints white, as the material that is not touched), a **clone stamp** (Ctrl+click, Cmd+click on a Mac, where to copy from, then paint) and a **fill** of the area of similar greys around a click. The colours are greys only. Size, hardness and opacity of the brush, and the tolerance of the fill, are set in the column on the left; Undo and Redo go back and forth. The wheel zooms, the right or the middle button moves the picture. Nothing changes in the drawing until **Apply**.

**Select area** in the photo editor marks a part of the picture: drag over it. The brush, the eraser, the clone stamp and the fill then work only inside it. **Cut out** (Ctrl+X) puts that part into the clipboard and leaves white in its place, **Copy** (Ctrl+C) only puts it there, **Delete** makes it white and **Escape** drops the selection. **Paste as a new picture** (Ctrl+V) puts the picture of the clipboard on the page as a picture of its own, on the layer of the edited one and with as many millimetres to a pixel: a part copied in the editor lands exactly where it lay, a picture from another program at the corner of the edited one. **Crop to selection** keeps only the selected part; with **Apply** the picture on the page becomes that part, in the same place. Undo brings back what was cut or cropped.

**Convert to image…** (shapes selected, no picture among them) turns them into one picture. The window shows the preview, the resolution (DPI) and the size of the picture, whether the closed shapes are filled and how wide the lines are. **Delete the objects afterwards** removes the shapes once the picture is made; **Hide the objects** leaves their outlines out of the preview only. The picture is placed where the shapes were, on a layer that holds no other shapes (the layer of the shapes when they are deleted, a layer with pictures, or an empty one).

**Hide the picture** in the windows **Trace image** and **Style trace** shows the result alone in the preview, without the picture under it. The result is a group in which every closed line is an object of its own; **Ungroup** sets them free, and a hole stays a hole as long as it is in the group with its outline. In the window **Trace image**, **Auto** under **Threshold** puts the threshold halfway between the background and the shapes, and **Smoothing** (0–10) takes the ripples out of the outlines while sharp corners stay; 0 turns it off. The outline runs between the pixels, where the greys at an edge say it is. For an outline along the very sides of the pixels set **Simplify** and **Smoothing** to 0 and clear **Smooth curves**.

**Arrange → Style trace…** draws a picture again as lines in one of 21 styles (squiggles, a spiral, stippling, hatching, flow lines, one continuous line…): see [Style Trace](Style-Trace).

**View → Background picture…** puts a photo or a scan under the drawing, to draw over. It is saved with the project.

## The clipart gallery

The **Clipart** tab has ready-made pictures, in a gallery shared with the other programs; **Insert → Online clipart…** searches free pictures on the internet.

## The right panel

The tabs are **Properties**, **Layers**, **Clipart** and **Description**. See [Panes and Tabs](Panes-and-Tabs#the-right-panel).

## Ruler, selection and the node bar

* **Ruler (M):** the tool after **Zoom out (X)** in the palette. Drag from one point to another, or click two points: a line over the drawing shows the length, ΔX, ΔY and the angle, in the units of the program. A point near a node of a shape takes the node itself (otherwise the grid when snapping is on). A click on a straight segment of a shape (a side of a rectangle, a line) measures that segment. The measurement stays until the next one, **Esc** or another tool; nothing in the drawing is changed.
* **Right click with a tool** (a shape, the pen, the node tool, the ruler…) works as a double **Esc**: back to **Select (V)** with nothing selected; a line being drawn with the pen is finished first. With the select tool the right click opens the context menu as before.
* **Several objects selected:** besides the frame of the whole selection, every object has a thin dashed frame of its own.
* **The node bar** shows the keys after the names: **Corner (C)**, **To line (L)**, **To curve (S)**, **Add node (I)**, **Delete node (D)**, **Round (R)**, **Break (B)**. **Open / close** is gone: **Break (B)** opens a path, and a path is closed by dropping one of its ends onto the other.
* **A layer that is not made** (its output switched off) shows its objects faded towards the work area.

* **Pictures:** TIFF (`.tif`, `.tiff`) is read too, as PNG, JPEG, BMP, GIF and WebP.

## Dimensions on the work area, the ruler and the node menu

* **Dimensions** (the button next to **Toolpaths** on the bar over the work area) shows the drawing as on a technical drawing: the width and height of the whole and of every outline (the outside and the holes of a shape each by itself), and the diameters of the round ones, the same ones named once (**4 × Ø 6**). It changes nothing in the drawing.
* **Ruler (M)** takes a node of a shape (a square marks it), the middle of a segment (a diamond) or the centre of a circle or an ellipse (a circle). A click on a circle shows its radius from the centre to the point clicked and its diameter; on an ellipse both radii and the radius to the point; on a curve its length, and when the curve is an arc of a circle, the radius drawn from the centre to the point clicked and its length.
* **Node edit:** a right click on a node or a segment opens the menu of the node bar; **Smooth** has the key **G**, and the radius of **Round (R)** stands after its button.

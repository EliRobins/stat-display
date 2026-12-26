#ifndef COLORS_H_
#define COLORS_H_

const int TRANSPARENT = 0x00000000; // Used for drawing the display when it's not visible

const int BACKGROUND_OPACITY = 0xF4 << 24; // << 24 is so that it aligns properly with the colors

// These colors are for the everforest color scheme
const int RED             = 0xE67E80 + BACKGROUND_OPACITY;
const int BLUE            = 0x7FBBB3 + BACKGROUND_OPACITY; // The color for the active workspace
const int PURPLE          = 0xD699B6 + BACKGROUND_OPACITY;
const int AQUA            = 0x83C092 + BACKGROUND_OPACITY;
const int BACKGROUND0     = 0x2D353B + BACKGROUND_OPACITY; // The main background color
const int BACKGROUND1     = 0x343F44 + BACKGROUND_OPACITY; // The border color
const int BACKGROUND2     = 0x3D484D + BACKGROUND_OPACITY; // The color for inactive workspaces without any windows
const int BACKGROUND_BLUE = 0x3A515D + BACKGROUND_OPACITY; // The color for inactive workspaces with windows

const int BORDER_RADIUS = 30; // The radius of the rounding at the display's corners
const int BORDER_THICKNESS = 1; // The thickness of the border

const int DISPLAYED_WORKSPACES = 4;
const int WORKSPACE_BUBBLE_WIDTH = 35;
const int WORKSPACE_BUBBLE_HEIGHT = 20;
const int WORKSPACE_BUBBLE_RADIUS = 10;
const int WORKSPACE_BUBBLE_PADDING = 5;

#endif

#include "client.h"
#include "../c_protocols/wlr-layer-shell-unstable-v1.h"
#include <signal.h>
#include "config.h"

typedef enum {
    Active,
    InactiveWithWindows,
    InactiveEmpty,
} WorkspaceState;

// This struct contains all of data the display needs
typedef struct {
    int display_width, display_height;
    int dt;
    WorkspaceState *workspaces; // This array must have a length of DISPLAYED_WORKSPACES
    char *battery;
    char *time;
    char *volume;
    bool shown;
} State;

// This draws a rectangle in a certain color
void draw_rect(uint32_t *pixels, int x1, int y1, int x2, int y2, int display_width, int display_height, int color) {
    for (int y = y1; y < y2; ++y) {
        for (int x = x1; x < x2; ++x) {
            pixels[y * display_width + x] = color;
        }
    }
}

// This draws the inital border around the edges of the display (some will be overwritten by the circles)
void draw_border(uint32_t *pixels, int display_width, int display_height, int color) {
    for (int y = 0; y < BORDER_THICKNESS; ++y) {
        for (int x = 0; x < display_width; ++x) {
            pixels[y * display_width + x] = color;
        }
    }

    for (int y = display_height - BORDER_THICKNESS; y < display_height; ++y) {
        for (int x = 0; x < display_width; ++x) {
            pixels[y * display_width + x] = color;
        }
    }

    for (int x = 0; x < BORDER_THICKNESS; ++x) {
        for (int y = 0; y < display_height; ++y) {
            pixels[y * display_width + x] = color;
        }
    }

    for (int x = display_width - BORDER_THICKNESS; x < display_width; ++x) {
        for (int y = 0; y < display_height; ++y) {
            pixels[y * display_width + x] = color;
        }
    }
}

int square_distance(int x1, int y1, int x2, int y2) {
    return (x2 - x1) * (x2 - x1) + (y2 - y1) * (y2 - y1);
}

// This draws the outside of a circle bounded in a square; the part of the square not in the circle. On the boundary, it draws a border
void draw_bordered_circle(uint32_t *pixels, int x_coord, int y_coord, int width, int height, int display_width, int display_height, int radius, int thickness, int border_color, int outside_color) {
    for (int y = y_coord; y < y_coord + radius; ++y) {
        for (int x = x_coord; x < x_coord + radius; ++x) {
            int square_dist = square_distance(x, y, x_coord + radius - 1, y_coord + radius - 1);
            if (square_dist < radius * radius) {
                continue;
            } else if (square_dist < (radius + thickness) * (radius + thickness)) {
                pixels[y * display_width + x] = border_color;
            } else {
                pixels[y * display_width + x] = outside_color;
            }
        }
    }

    for (int y = y_coord; y < y_coord + radius; ++y) {
        for (int x = x_coord + width - radius; x < x_coord + width; ++x) {
            int square_dist = square_distance(x, y, x_coord + width - radius, y_coord + radius - 1);
            if (square_dist < radius * radius) {
                continue;
            } else if (square_dist < (radius + thickness) * (radius + thickness)) {
                pixels[y * display_width + x] = border_color;
            } else {
                pixels[y * display_width + x] = outside_color;
            }
        }
    }

    for (int y = y_coord + height - radius; y < y_coord + height; ++y) {
        for (int x = x_coord; x < x_coord + radius; ++x) {
            int square_dist = square_distance(x, y, x_coord + radius - 1, y_coord + height - radius);
            if (square_dist < radius * radius) {
                continue;
            } else if (square_dist < (radius + thickness) * (radius + thickness)) {
                pixels[y * display_width + x] = border_color;
            } else {
                pixels[y * display_width + x] = outside_color;
            }
        }
    }

    for (int y = y_coord + height - radius; y < y_coord + height; ++y) {
        for (int x = x_coord + width - radius; x < x_coord + width; ++x) {
            int square_dist = square_distance(x, y, x_coord + width - radius, y_coord + height - radius);
            if (square_dist < radius * radius) {
                continue;
            } else if (square_dist < (radius + thickness) * (radius + thickness)) {
                pixels[y * display_width + x] = border_color;
            } else {
                pixels[y * display_width + x] = outside_color;
            }
        }
    }
}

void draw_workspaces(uint32_t *pixels, WorkspaceState *workspaces, int display_width, int display_height) {
    const int Y = 3 * display_height / 4 - WORKSPACE_BUBBLE_HEIGHT / 2;
    for (int i = 0; i < DISPLAYED_WORKSPACES; ++i) {
        int x = display_width / 2 + (int)((i - (float) DISPLAYED_WORKSPACES / 2) * (WORKSPACE_BUBBLE_WIDTH + WORKSPACE_BUBBLE_PADDING));
        int color;
        switch (workspaces[i]) {
            case Active:
                color = BLUE;
                break;
            case InactiveWithWindows:
                color = BACKGROUND_BLUE;
                break;
            case InactiveEmpty:
                color = BACKGROUND2;
                break;
        }
        draw_rect(pixels, x, Y, x + WORKSPACE_BUBBLE_WIDTH, Y + WORKSPACE_BUBBLE_HEIGHT, display_width, display_height, color);
        draw_bordered_circle(pixels, x, Y, WORKSPACE_BUBBLE_WIDTH, WORKSPACE_BUBBLE_HEIGHT, display_width, display_height, WORKSPACE_BUBBLE_RADIUS, 0, BACKGROUND0, BACKGROUND0);
    }
}

// This draws all of the information to the display, including the current workspace, battery percentage, time, and volume
void draw_display(uint32_t *pixels, int display_width, int display_height, State *state) {
    // Fill the display
    draw_rect(pixels, 0, 0, display_width, display_height, display_width, display_height, BACKGROUND0);

    // If BORDER_THICKNESS is too large, the function won't work as intended
    if (BORDER_THICKNESS < display_width && BORDER_THICKNESS < display_height) {
        draw_border(pixels, display_width, display_height, BACKGROUND1);
    }

    // If BORDER_RADIUS or BORDER_THICKNESS is too large, the circle drawing function won't work as intended, so we have to check that the circles won't overlap
    if (BORDER_RADIUS + BORDER_THICKNESS < display_width / 2 && BORDER_RADIUS + BORDER_THICKNESS < display_height / 2) {
        // Draw circles for the edges of the rectangle
        draw_bordered_circle(pixels, 0, 0, display_width, display_height, display_width, display_height, BORDER_RADIUS, BORDER_THICKNESS, BACKGROUND1, TRANSPARENT);
    }

    // The bounds check for this was annoying enough that I decided not to write it
    draw_workspaces(pixels, state->workspaces, display_width, display_height);
}

// This function fills out the 
void render_pixels(uint32_t *pixels, int display_width, int display_height, void *data) {
    State *state = data;

    state->display_width = display_width, state->display_height = display_height;

    if (state->shown) {
        draw_display(pixels, display_width, display_height, state);
    } else {
        draw_rect(pixels, 0, 0, display_width, display_height, display_width, display_height, TRANSPARENT);
    }
}

// We have to declare state globally here so that the sig_handler function can access it
State state;

// This function toggles the display's visibility whenever the SIGUSR1 signal is received
void sig_handler(int sig) {
    if (sig == SIGUSR1) {
        state.shown = !state.shown;
    }
}

int main_wrapped() {
    SurfaceConfig config = {
        .width = 290, .height = 80,
        .title = "Stat Display",
        .anchor = ZWLR_LAYER_SURFACE_V1_ANCHOR_TOP | ZWLR_LAYER_SURFACE_V1_ANCHOR_RIGHT,
        .layer = ZWLR_LAYER_SHELL_V1_LAYER_TOP,
        .margins = { .top = 10, .right = 10, },
        .interactivity = ZWLR_LAYER_SURFACE_V1_KEYBOARD_INTERACTIVITY_NONE,
    };

    WorkspaceState workspaces[DISPLAYED_WORKSPACES];
    for (int i = 0; i < DISPLAYED_WORKSPACES; ++i) {
        workspaces[i] = InactiveEmpty;
    }

    // Initialize the display as shown and with default empty workspaces, leaving everything else as it's default value to be set later
    state = (State) {
        .shown = true,
        .workspaces = workspaces,
    };
    ClientState *client_state = init(&config, &state);

    // Attach the signal handler
    signal(SIGUSR1, sig_handler);

    // display_dispatch blocks until the next frame should happen
    while (display_dispatch(client_state)) {
        if (should_close(client_state)) break;
        // Update the time since the last frame
        state.dt = get_dt(client_state);
    }

    free(client_state);

    return 0;
}

/*int main() {
    return main_wrapped();
}*/

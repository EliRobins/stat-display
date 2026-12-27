#ifndef CLIENT_H_
#define CLIENT_H_

#include <stdint.h>
#include <stdbool.h>
#include <stdlib.h>
#include <wayland-client.h>

// The client_state struct is defined in the client.c file
struct client_state;
typedef struct client_state ClientState;

typedef struct {
    int top;
    int right;
    int bottom;
    int left;
} Margins;

typedef struct {
    // Display width and height
    int width;
    int height;
    // This probably won't affect much, just how the WM might display it
    char *title;
    // Basically the location of the display onscreen, as a bitmap. Possible values: ZWLR_LAYER_SURFACE_V1_ANCHOR_(TOP, RIGHT, BOTTOM, LEFT)
    uint32_t anchor;
    // This controls the layer onscreen that the display should be displayed at. Possible values: ZWLR_LAYER_SHELL_V1_LAYER_(BACKGROUND, BOTTOM, TOP, OVERLAY)
    uint32_t layer;
    // This sets the margins to the sides of the screen. Only the margins relevant to the anchor will be used
    Margins margins;
    // This controls how the keyboard interacts with the display. Possible values: ZWLR_LAYER_SURFACE_V1_KEYBOARD_INTERACTIVITY_(NONE, EXCLUSIVE, ON_DEMAND)
    uint32_t interactivity;
} SurfaceConfig;

// Initializes a client based on a SurfaceConfig
ClientState *init(SurfaceConfig *config, void *user_data);
// This is blocking
int display_dispatch(ClientState *client_state);
// Whether or not the display should close
bool should_close(ClientState *client_state);
// Set the size of the display
void set_size(ClientState *client_state, uint32_t width, uint32_t height);
// The time of the last frame
uint32_t get_last_frame(ClientState *client_state);
// The time difference between frames
uint32_t get_dt(ClientState *client_state);
// The width of the display
int get_width(ClientState *client_state);
// The height of the display
int get_height(ClientState *client_state);

// This is not implemented in client.c
// Since this is the only function you would ever really have to change, splitting it up makes everything seem a lot simpler than it actually is
void render_pixels(uint32_t *pixels, int width, int height, void *data);

#endif

// What the shim draws, checked pixel for pixel on a framebuffer: each case
// draws with the call under test and again with calls already exact, and the
// two buffers must match. Built and run by the repository's gate.

#include <cstdio>
#include <cstring>
#include <vector>

#include "xpui_fui.h"

namespace {

constexpr int kWidth = 64;
constexpr int kHeight = 32;
constexpr size_t kBytes = ((kWidth + 7) / 8) * kHeight;

int failures = 0;

// A blank framebuffer the shim draws into, attached and cleared.
std::vector<uint8_t> fresh() {
  std::vector<uint8_t> frame(kBytes, 0);
  xpui_fui_attach(frame.data(), kWidth, kHeight);
  xpui_fui_set_clip(0, 0, 0, 0);
  xpui_fui_clear();
  return frame;
}

void expect(const char* what, const std::vector<uint8_t>& got, const std::vector<uint8_t>& want) {
  if (std::memcmp(got.data(), want.data(), kBytes) == 0) return;
  std::fprintf(stderr, "FAILED: %s\n", what);
  failures++;
}

// The light dither, drawn a pixel at a time: ink where (x + y) is odd on the
// SCREEN, whatever rect or clip asked for it.
void ditherByHand(int x, int y, int w, int h) {
  xpui_fui_fill_rect(x, y, w, h, 0);
  for (int row = y; row < y + h; row++)
    for (int col = x; col < x + w; col++)
      if ((col + row) & 1) xpui_fui_fill_rect(col, row, 1, 1, 1);
}

}  // namespace

int main() {
  // A clip starting on an odd row does not flip the dither's parity.
  {
    auto got = fresh();
    xpui_fui_set_clip(0, 3, kWidth, kHeight - 3);
    xpui_fui_fill_rect_dither(4, 1, 20, 12, 1);
    auto want = fresh();
    ditherByHand(4, 3, 20, 10);
    expect("a dither under a clip on an odd row keeps the screen's parity", got, want);
  }
  // A grey line one pixel thin shows on an odd row and an odd column as on
  // an even one: every other pixel inked.
  {
    auto got = fresh();
    xpui_fui_fill_rect_dither(3, 5, 40, 1, 1);
    xpui_fui_fill_rect_dither(51, 3, 1, 20, 1);
    auto want = fresh();
    ditherByHand(3, 5, 40, 1);
    ditherByHand(51, 3, 1, 20);
    expect("a grey hairline on an odd row or column is half inked", got, want);
  }
  // A grey fill replaces what was under it: half its pixels are paper.
  {
    auto got = fresh();
    xpui_fui_fill_rect(2, 2, 30, 20, 1);
    xpui_fui_fill_rect_dither(2, 2, 30, 20, 1);
    auto want = fresh();
    ditherByHand(2, 2, 30, 20);
    expect("a dither over ink clears what it covers", got, want);
  }
  // A square fill is cut at the clip's left edge, as a rect fill is.
  {
    auto got = fresh();
    xpui_fui_set_clip(10, 0, kWidth - 10, kHeight);
    xpui_fui_fill_shape(0, 4, 30, 8, 0, 0);
    auto want = fresh();
    xpui_fui_fill_rect(10, 4, 20, 8, 1);
    expect("a square fill respects the clip's left edge", got, want);
  }
  // Ink tag 1 is paper, any other ink: each drawn where it shows.
  {
    auto got = fresh();
    xpui_fui_fill_rect(0, 0, 32, kHeight, 1);
    xpui_fui_fill_shape(4, 4, 10, 10, 0, 1);
    xpui_fui_fill_shape(40, 4, 10, 10, 0, 7);
    auto want = fresh();
    xpui_fui_fill_rect(0, 0, 32, kHeight, 1);
    xpui_fui_fill_rect(4, 4, 10, 10, 0);
    xpui_fui_fill_rect(40, 4, 10, 10, 1);
    expect("tag 1 is paper and any other tag is ink", got, want);
  }
  // A rounded fill is cut exactly at the clip's left edge: the whole shape,
  // less what lies left of the clip.
  {
    auto got = fresh();
    xpui_fui_set_clip(10, 0, kWidth - 10, kHeight);
    xpui_fui_fill_shape(0, 4, 30, 12, 5, 0);
    auto want = fresh();
    xpui_fui_fill_shape(0, 4, 30, 12, 5, 0);
    xpui_fui_fill_rect(0, 0, 10, kHeight, 0);
    expect("a rounded fill respects the clip's left edge", got, want);
  }
  // A rect wider than 16 bits fills what shows of it, not nothing.
  {
    auto got = fresh();
    xpui_fui_fill_rect(-40000, 0, 80000, 8, 1);
    xpui_fui_fill_rect_dither(-40000, 8, 80000, 8, 1);
    auto want = fresh();
    xpui_fui_fill_rect(0, 0, kWidth, 8, 1);
    ditherByHand(0, 8, kWidth, 8);
    expect("a rect wider than 16 bits fills what shows", got, want);
  }
  if (failures == 0) std::puts("6 checks");
  return failures == 0 ? 0 : 1;
}

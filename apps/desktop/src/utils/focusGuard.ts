/**
 * Determines whether focus should be moved programmatically to the palette search input.
 * Avoids stealing focus if the user already focused the input or another element inside the palette.
 */
export function shouldFocusPaletteInput(
  paletteOpen: boolean,
  isInputFocused: boolean,
  isInsidePalette: boolean,
): boolean {
  if (!paletteOpen) return false;
  if (isInputFocused || isInsidePalette) return false;
  return true;
}

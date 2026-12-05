export type Locale = "fr" | "en";

export type Preferences = {
  locale: Locale;
  accent: string;
  weeklyGoalMinutes: number;
  notifications: boolean;
  browser: boolean;
};

export const validAccent = /^#[0-9a-f]{6}$/i;

export function accentInk(hex: string) {
  const channels = [1, 3, 5].map((index) => {
    const channel = Number.parseInt(hex.slice(index, index + 2), 16) / 255;
    return channel <= 0.04045 ? channel / 12.92 : ((channel + 0.055) / 1.055) ** 2.4;
  });
  const luminance = channels[0] * 0.2126 + channels[1] * 0.7152 + channels[2] * 0.0722;
  return luminance > 0.179 ? "#000000" : "#ffffff";
}

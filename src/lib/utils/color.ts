export function charToHex(letter: string, { saturation = 55, lightness = 70 } = {}) {
  const charCode = letter.toUpperCase().charCodeAt(0)
  const hue = (charCode * 137.508) % 360

  const k = (n: number) => (n + hue / 30) % 12
  const a = (saturation * Math.min(lightness, 100 - lightness)) / 100
  const f = (n: number) => lightness - a * Math.max(-1, Math.min(k(n) - 3, 9 - k(n), 1))

  const toHex = (value: number) =>
    Math.round(value * 2.55)
      .toString(16)
      .padStart(2, '0')

  return `#${toHex(f(0))}${toHex(f(8))}${toHex(f(4))}`
}

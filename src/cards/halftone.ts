// Halftone weather picture: draw a soft shape, then redraw it as a grid of dots
// whose size follows brightness. A few teal sparkles around it.

type Shape = "sun" | "partly" | "cloud" | "fog" | "rain" | "snow" | "storm";

export function shapeFor(code: number): Shape {
  if (code === 0) return "sun";
  if (code <= 2) return "partly";
  if (code === 3) return "cloud";
  if (code <= 48) return "fog";
  if (code <= 67 || (code >= 80 && code <= 82)) return "rain";
  if (code <= 77 || code === 85 || code === 86) return "snow";
  return "storm";
}

function cloud(g: CanvasRenderingContext2D, w: number, h: number, dy = 0) {
  const c = (x: number, y: number, r: number) => {
    g.moveTo(x * w + r * h, (y + dy) * h);
    g.arc(x * w, (y + dy) * h, r * h, 0, Math.PI * 2);
  };
  g.beginPath();
  c(0.36, 0.56, 0.2);
  c(0.52, 0.42, 0.28);
  c(0.68, 0.56, 0.2);
  g.rect(0.36 * w, (0.48 + dy) * h, 0.32 * w, 0.28 * h);
  g.fill();
}

function drawShape(g: CanvasRenderingContext2D, shape: Shape, w: number, h: number) {
  g.fillStyle = "#fff";
  g.strokeStyle = "#fff";
  switch (shape) {
    case "sun":
      g.beginPath();
      g.arc(w / 2, h / 2, h * 0.32, 0, Math.PI * 2);
      g.fill();
      break;
    case "partly":
      g.beginPath();
      g.arc(w * 0.62, h * 0.36, h * 0.24, 0, Math.PI * 2);
      g.fill();
      g.globalAlpha = 0.75;
      cloud(g, w, h, 0.08);
      g.globalAlpha = 1;
      break;
    case "cloud":
      cloud(g, w, h);
      break;
    case "fog":
      cloud(g, w, h, -0.1);
      g.lineWidth = h * 0.06;
      for (const y of [0.78, 0.9]) {
        g.beginPath();
        g.moveTo(w * 0.3, h * y);
        g.lineTo(w * 0.72, h * y);
        g.stroke();
      }
      break;
    case "rain":
    case "storm":
    case "snow":
      cloud(g, w, h, -0.14);
      if (shape === "rain") {
        g.lineWidth = h * 0.035;
        for (let i = 0; i < 5; i++) {
          const x = w * (0.36 + i * 0.07);
          g.beginPath();
          g.moveTo(x, h * 0.72);
          g.lineTo(x - w * 0.025, h * 0.92);
          g.stroke();
        }
      } else if (shape === "snow") {
        for (let i = 0; i < 6; i++) {
          g.beginPath();
          g.arc(w * (0.36 + (i % 3) * 0.13), h * (0.74 + Math.floor(i / 3) * 0.13), h * 0.035, 0, Math.PI * 2);
          g.fill();
        }
      } else {
        g.beginPath();
        g.moveTo(w * 0.54, h * 0.62);
        g.lineTo(w * 0.46, h * 0.8);
        g.lineTo(w * 0.52, h * 0.8);
        g.lineTo(w * 0.47, h * 0.97);
        g.lineTo(w * 0.6, h * 0.74);
        g.lineTo(w * 0.53, h * 0.74);
        g.closePath();
        g.fill();
      }
      break;
  }
}

/** Seeded random so the sparkles don't jump on every re-render. */
function rng(seed: number) {
  return () => ((seed = (seed * 16807) % 2147483647) - 1) / 2147483646;
}

export function renderHalftone(canvas: HTMLCanvasElement, code: number) {
  const dpr = window.devicePixelRatio || 1;
  const w = canvas.clientWidth;
  const h = canvas.clientHeight;
  canvas.width = Math.round(w * dpr);
  canvas.height = Math.round(h * dpr);
  const step = 4;
  const cols = Math.floor(w / step);
  const rows = Math.floor(h / step);

  // Soft mask at grid resolution.
  const mask = document.createElement("canvas");
  mask.width = cols;
  mask.height = rows;
  const m = mask.getContext("2d")!;
  m.filter = "blur(1.2px)";
  drawShape(m, shapeFor(code), cols, rows);
  const px = m.getImageData(0, 0, cols, rows).data;

  const g = canvas.getContext("2d")!;
  g.scale(dpr, dpr);
  g.clearRect(0, 0, w, h);
  g.fillStyle = "#f2f2f2";
  for (let y = 0; y < rows; y++) {
    for (let x = 0; x < cols; x++) {
      const a = px[(y * cols + x) * 4 + 3] / 255;
      if (a < 0.06) continue;
      g.beginPath();
      g.arc(x * step + step / 2, y * step + step / 2, (step / 2) * Math.sqrt(a) * 0.95, 0, Math.PI * 2);
      g.fill();
    }
  }

  const r = rng(code + 7);
  g.fillStyle = "#2ee6c5";
  for (let i = 0; i < 9; i++) {
    g.globalAlpha = 0.4 + r() * 0.6;
    g.fillRect(Math.round(r() * w), Math.round(r() * h), 2, 2);
  }
  g.globalAlpha = 1;
}

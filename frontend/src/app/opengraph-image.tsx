import { ImageResponse } from "next/og";

export const alt = "Sumox Studios — Building the next generation of software.";
export const size = { width: 1200, height: 630 };
export const contentType = "image/png";

export default function OpengraphImage() {
  return new ImageResponse(
    (
      <div
        style={{
          width: "100%",
          height: "100%",
          display: "flex",
          flexDirection: "column",
          justifyContent: "space-between",
          padding: "72px 80px",
          background: "#0f1113",
          backgroundImage:
            "linear-gradient(to right, rgba(255,255,255,0.05) 1px, transparent 1px), linear-gradient(to bottom, rgba(255,255,255,0.05) 1px, transparent 1px)",
          backgroundSize: "56px 56px",
          color: "#f4f5f7",
          fontFamily: "sans-serif",
        }}
      >
        <div style={{ display: "flex", alignItems: "center", gap: 20 }}>
          <svg width="72" height="72" viewBox="0 0 32 32">
            <rect width="32" height="32" rx="8" fill="#1D2026" />
            <path
              d="M21.5 10.25h-8.25a2.875 2.875 0 0 0 0 5.75h5.5a2.875 2.875 0 0 1 0 5.75H10.5"
              fill="none"
              stroke="#F2762E"
              strokeWidth="3.1"
              strokeLinecap="round"
              strokeLinejoin="round"
            />
          </svg>
          <div style={{ display: "flex", fontSize: 40, fontWeight: 600, letterSpacing: -1 }}>
            Sumox<span style={{ color: "#9aa1ab", marginLeft: 12 }}>Studios</span>
          </div>
        </div>
        <div style={{ display: "flex", flexDirection: "column" }}>
          <div style={{ fontSize: 76, fontWeight: 700, letterSpacing: -3, lineHeight: 1.05, maxWidth: 980 }}>
            Building the next generation of software.
          </div>
          <div style={{ marginTop: 28, fontSize: 30, color: "#9aa1ab", maxWidth: 940 }}>
            An independent development studio creating software, tools, and digital experiences.
          </div>
        </div>
        <div style={{ display: "flex", justifyContent: "space-between", fontSize: 26, color: "#9aa1ab" }}>
          <span>sumox.net</span>
          <span style={{ color: "#F2762E" }}>api.sumox.net</span>
        </div>
      </div>
    ),
    size,
  );
}

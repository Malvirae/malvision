export function AmbientBackdrop() {
  return (
    <div
      aria-hidden
      className="fixed inset-0 z-0 pointer-events-none overflow-hidden select-none"
    >
      <div
        className="aurora-orb aurora-orb-1"
        style={{ background: "radial-gradient(circle, var(--aurora-1) 0%, transparent 68%)" }}
      />
      <div
        className="aurora-orb aurora-orb-2"
        style={{ background: "radial-gradient(circle, var(--aurora-2) 0%, transparent 68%)" }}
      />
      <div
        className="aurora-orb aurora-orb-3"
        style={{ background: "radial-gradient(circle, var(--aurora-3) 0%, transparent 70%)" }}
      />
      <div
        className="aurora-orb aurora-orb-4"
        style={{ background: "radial-gradient(circle, var(--aurora-4) 0%, transparent 70%)" }}
      />

      <svg
        className="absolute inset-0 w-full h-full opacity-[0.03] mix-blend-overlay"
        xmlns="http://www.w3.org/2000/svg"
      >
        <filter id="mv-aurora-grain">
          <feTurbulence
            type="fractalNoise"
            baseFrequency="0.82"
            numOctaves="3"
            stitchTiles="stitch"
          />
        </filter>
        <rect width="100%" height="100%" filter="url(#mv-aurora-grain)" />
      </svg>
    </div>
  );
}

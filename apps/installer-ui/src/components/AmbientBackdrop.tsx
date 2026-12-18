export function AmbientBackdrop() {
  return (
    <div aria-hidden className="fixed inset-0 z-0 pointer-events-none overflow-hidden select-none">
      <div
        className="aurora-orb"
        style={{
          top: "-28%",
          left: "-18%",
          width: "390px",
          height: "390px",
          background: "radial-gradient(circle, rgba(79,70,229,0.42) 0%, transparent 68%)",
          animation: "auroraDriftA 18s ease-in-out infinite alternate",
        }}
      />
      <div
        className="aurora-orb"
        style={{
          top: "-22%",
          right: "-16%",
          width: "360px",
          height: "360px",
          background: "radial-gradient(circle, rgba(6,182,212,0.34) 0%, transparent 68%)",
          animation: "auroraDriftB 21s ease-in-out infinite alternate",
        }}
      />
      <div
        className="aurora-orb"
        style={{
          bottom: "-30%",
          left: "18%",
          width: "380px",
          height: "340px",
          background: "radial-gradient(circle, rgba(124,58,237,0.34) 0%, transparent 70%)",
          animation: "auroraDriftC 20s ease-in-out infinite alternate",
        }}
      />
      <svg
        className="absolute inset-0 w-full h-full opacity-[0.03] mix-blend-overlay"
        xmlns="http://www.w3.org/2000/svg"
      >
        <filter id="mv-setup-grain">
          <feTurbulence type="fractalNoise" baseFrequency="0.8" numOctaves="3" stitchTiles="stitch" />
        </filter>
        <rect width="100%" height="100%" filter="url(#mv-setup-grain)" />
      </svg>
    </div>
  );
}

import {
  AbsoluteFill,
  Img,
  Series,
  interpolate,
  spring,
  staticFile,
  useCurrentFrame,
  useVideoConfig,
} from "remotion";

const C = {
  bg: "#0d1117",
  surface: "#161b22",
  surface2: "#1c232d",
  border: "#2d333b",
  text: "#e6edf3",
  muted: "#8b949e",
  accent: "#da3633",
  accentHover: "#f85149",
  ok: "#3fb950",
  warn: "#d29922",
};

const FONT = "'Segoe UI', system-ui, sans-serif";

const Backdrop: React.FC = () => (
  <AbsoluteFill style={{ background: C.bg }}>
    <div
      style={{
        position: "absolute",
        inset: 0,
        background:
          "radial-gradient(ellipse 70% 55% at 50% 42%, rgba(218,54,51,0.13), transparent 70%)",
      }}
    />
  </AbsoluteFill>
);

const Logo: React.FC<{ size: number }> = ({ size }) => (
  <Img
    src={staticFile("app-icon.png")}
    style={{
      width: size,
      height: size,
      borderRadius: size * 0.22,
      boxShadow: "0 20px 80px rgba(218,54,51,0.35)",
    }}
  />
);

const SceneIntro: React.FC = () => {
  const frame = useCurrentFrame();
  const { fps } = useVideoConfig();

  const iconScale = spring({ frame, fps, config: { damping: 12, mass: 0.7 } });
  const titleOp = interpolate(frame, [18, 34], [0, 1], {
    extrapolateLeft: "clamp",
    extrapolateRight: "clamp",
  });
  const titleY = interpolate(frame, [18, 34], [30, 0], {
    extrapolateLeft: "clamp",
    extrapolateRight: "clamp",
  });
  const tagOp = interpolate(frame, [34, 50], [0, 1], {
    extrapolateLeft: "clamp",
    extrapolateRight: "clamp",
  });

  return (
    <AbsoluteFill style={{ justifyContent: "center", alignItems: "center" }}>
      <div style={{ transform: `scale(${iconScale})` }}>
        <Logo size={210} />
      </div>
      <div
        style={{
          marginTop: 42,
          fontFamily: FONT,
          fontSize: 76,
          fontWeight: 700,
          color: C.text,
          opacity: titleOp,
          transform: `translateY(${titleY}px)`,
        }}
      >
        DBD Community Banlist
      </div>
      <div
        style={{
          marginTop: 14,
          fontFamily: FONT,
          fontSize: 36,
          color: C.muted,
          opacity: tagOp,
        }}
      >
        Know who joined your lobby — before the match starts.
      </div>
    </AbsoluteFill>
  );
};

const PlayerCard: React.FC<{
  name: string;
  character: string;
  index: number;
  banned?: boolean;
}> = ({ name, character, index, banned }) => {
  const frame = useCurrentFrame();
  const { fps } = useVideoConfig();

  const enter = spring({
    frame: frame - index * 7,
    fps,
    config: { damping: 14, mass: 0.8 },
  });
  const x = interpolate(enter, [0, 1], [120, 0]);

  const alert = spring({
    frame: frame - 38,
    fps,
    config: { damping: 11, mass: 0.6 },
  });
  const border = banned
    ? interpolate(alert, [0, 1], [0, 1], {
        extrapolateLeft: "clamp",
        extrapolateRight: "clamp",
      })
    : 0;
  const pulse = banned
    ? 0.5 + 0.5 * Math.sin((frame - 38) / 6)
    : 0;

  return (
    <div
      style={{
        width: 560,
        padding: "22px 30px",
        borderRadius: 16,
        background: banned
          ? `rgba(218,54,51,${0.10 + border * 0.16})`
          : C.surface,
        border: `2px solid ${
          banned && border > 0.01 ? C.accentHover : C.border
        }`,
        boxShadow:
          banned && border > 0.01
            ? `0 0 ${30 + pulse * 26}px rgba(248,81,73,${0.35 + pulse * 0.25})`
            : "none",
        transform: `translateX(${x}px)`,
        opacity: enter,
        display: "flex",
        flexDirection: "column",
        gap: 6,
      }}
    >
      <div
        style={{
          fontFamily: FONT,
          fontSize: 22,
          color: C.muted,
          textTransform: "uppercase",
          letterSpacing: 2,
        }}
      >
        {character}
      </div>
      <div
        style={{
          fontFamily: FONT,
          fontSize: 36,
          fontWeight: 600,
          color: banned && border > 0.01 ? C.accentHover : C.text,
        }}
      >
        {name}
      </div>
    </div>
  );
};

const SceneLobby: React.FC = () => {
  const frame = useCurrentFrame();
  const { fps } = useVideoConfig();

  const headOp = interpolate(frame, [0, 12], [0, 1], {
    extrapolateLeft: "clamp",
    extrapolateRight: "clamp",
  });

  const banner = spring({
    frame: frame - 40,
    fps,
    config: { damping: 9, mass: 0.8, stiffness: 160 },
  });
  const bannerScale = interpolate(banner, [0, 1], [2.2, 1]);

  return (
    <AbsoluteFill
      style={{
        justifyContent: "center",
        alignItems: "center",
        flexDirection: "column",
      }}
    >
      <div
        style={{
          opacity: headOp,
          fontFamily: FONT,
          fontSize: 28,
          color: C.ok,
          letterSpacing: 6,
          marginBottom: 34,
          display: "flex",
          alignItems: "center",
          gap: 14,
        }}
      >
        <span
          style={{
            width: 14,
            height: 14,
            borderRadius: 7,
            background: C.ok,
            boxShadow: `0 0 12px ${C.ok}`,
          }}
        />
        LOBBY DETECTED · OCR
      </div>

      <div style={{ display: "flex", flexDirection: "column", gap: 18 }}>
        <PlayerCard index={0} name="NoobHunter_BR" character="Claudette Morel" />
        <PlayerCard index={1} name="Mira Sombria" character="Nea Karlsson" />
        <PlayerCard index={2} name="TUNNEL_K1LL3R" character="Ace Visconti" banned />
        <PlayerCard index={3} name="dva main" character="Feng Min" />
      </div>

      <div
        style={{
          position: "absolute",
          top: "50%",
          left: "50%",
          transform: `translate(-50%, -50%) scale(${bannerScale}) rotate(-4deg)`,
          opacity: banner,
          padding: "26px 64px",
          background: C.accent,
          borderRadius: 12,
          fontFamily: FONT,
          fontSize: 64,
          fontWeight: 800,
          color: "#ffffff",
          letterSpacing: 4,
          boxShadow: "0 24px 90px rgba(0,0,0,0.6)",
          whiteSpace: "nowrap",
        }}
      >
        BANNED IN YOUR LOBBY
      </div>
    </AbsoluteFill>
  );
};

const FeatureChip: React.FC<{
  title: string;
  desc: string;
  color: string;
  index: number;
}> = ({ title, desc, color, index }) => {
  const frame = useCurrentFrame();
  const { fps } = useVideoConfig();

  const enter = spring({
    frame: frame - index * 9,
    fps,
    config: { damping: 13, mass: 0.7 },
  });
  const y = interpolate(enter, [0, 1], [60, 0]);

  return (
    <div
      style={{
        width: 480,
        padding: "34px 36px",
        borderRadius: 18,
        background: C.surface,
        border: `2px solid ${C.border}`,
        borderTop: `5px solid ${color}`,
        transform: `translateY(${y}px)`,
        opacity: enter,
      }}
    >
      <div
        style={{
          fontFamily: FONT,
          fontSize: 34,
          fontWeight: 700,
          color: C.text,
          marginBottom: 10,
        }}
      >
        {title}
      </div>
      <div style={{ fontFamily: FONT, fontSize: 25, color: C.muted }}>
        {desc}
      </div>
    </div>
  );
};

const SceneFeatures: React.FC = () => {
  return (
    <AbsoluteFill
      style={{
        justifyContent: "center",
        alignItems: "center",
        flexDirection: "row",
        gap: 34,
      }}
    >
      <FeatureChip
        index={0}
        title="Real-time OCR"
        desc="Reads the lobby from your screen — nothing to install."
        color={C.ok}
      />
      <FeatureChip
        index={1}
        title="Post-match history"
        desc="Ban after the match whoever earned it during it."
        color={C.warn}
      />
      <FeatureChip
        index={2}
        title="Steam stats"
        desc="Hours, ranks and bloodpoints right on the card."
        color={C.accent}
      />
    </AbsoluteFill>
  );
};

const SceneOutro: React.FC = () => {
  const frame = useCurrentFrame();
  const { fps } = useVideoConfig();

  const enter = spring({ frame, fps, config: { damping: 14, mass: 0.8 } });
  const y = interpolate(enter, [0, 1], [50, 0]);

  return (
    <AbsoluteFill
      style={{
        justifyContent: "center",
        alignItems: "center",
        opacity: enter,
        transform: `translateY(${y}px)`,
      }}
    >
      <Logo size={140} />
      <div
        style={{
          marginTop: 30,
          fontFamily: FONT,
          fontSize: 52,
          fontWeight: 700,
          color: C.text,
        }}
      >
        Never play in the dark again.
      </div>
      <div
        style={{
          marginTop: 12,
          fontFamily: FONT,
          fontSize: 28,
          color: C.muted,
          letterSpacing: 3,
        }}
      >
        WINDOWS · TAURI + SVELTE · FREE
      </div>
    </AbsoluteFill>
  );
};

export const Marketing: React.FC = () => {
  return (
    <AbsoluteFill style={{ background: C.bg }}>
      <Backdrop />
      <Series>
        <Series.Sequence durationInFrames={80}>
          <SceneIntro />
        </Series.Sequence>
        <Series.Sequence durationInFrames={110}>
          <SceneLobby />
        </Series.Sequence>
        <Series.Sequence durationInFrames={60}>
          <SceneFeatures />
        </Series.Sequence>
        <Series.Sequence durationInFrames={50}>
          <SceneOutro />
        </Series.Sequence>
      </Series>
    </AbsoluteFill>
  );
};
